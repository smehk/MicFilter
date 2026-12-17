using System;
using System.Linq;
using System.Threading;
using NAudio.CoreAudioApi;
using NAudio.CoreAudioApi.Interfaces;
using NAudio.Wave;

partial class Host
{
    static bool LabCable(MMDevice d) =>
        EndpointNames.Read(d).Interface.Equals(Brand.Name, StringComparison.OrdinalIgnoreCase);

#if DIRECT_MIC
    const string missing="Audio indisponible";
#elif USB_LAB
    static bool Cable(MMDevice d) => LabCable(d);
    const string missing = "USB de test absent";
#else
    static bool Cable(MMDevice d) => VbCable(d);
    const string missing = "VB-CABLE requis";
#endif

    static int inventoryVersion;
    static void InvalidateDevice(string id)
    {
        EndpointNames.Clear(id);
        Interlocked.Increment(ref inventoryVersion);
    }

    sealed class Notifications : IMMNotificationClient
    {
        public volatile string Input, Output, Endpoint;
        bool Relevant(string id) => Input == null || Output == null || Endpoint == null ||
            id == Input || id == Output || id == Endpoint;
        public void OnDeviceAdded(string id) { InvalidateDevice(id); if (Relevant(id)) change.Set(); else RefreshUi?.Invoke(); }
        public void OnDeviceRemoved(string id) { InvalidateDevice(id); if (Relevant(id)) change.Set(); else RefreshUi?.Invoke(); }
        public void OnDeviceStateChanged(string id, DeviceState state) => OnDeviceAdded(id);
        public void OnDefaultDeviceChanged(DataFlow flow, Role role, string id)
        {
            if (flow == DataFlow.Capture && role == Role.Communications && source == "") change.Set();
        }
        public void OnPropertyValueChanged(string id, PropertyKey property)
        {
            if (property.Equals(PropertyKeys.PKEY_AudioEngine_DeviceFormat) ||
                property.Equals(PropertyKeys.PKEY_Device_FriendlyName) ||
                property.Equals(PropertyKeys.PKEY_DeviceInterface_FriendlyName)) OnDeviceAdded(id);
        }
    }

    static void Report(string message)
    {
        status = message;
        RefreshUi?.Invoke();
    }

    static MMDevice Find(MMDeviceEnumerator devices, DataFlow flow, Func<MMDevice, bool> match)
    {
        foreach (var device in devices.EnumerateAudioEndPoints(flow, DeviceState.Active))
        {
            try { if (match(device)) return device; }
            catch (System.Runtime.InteropServices.COMException) { }
            device.Dispose();
        }
        return null;
    }

#if DIRECT_MIC
    sealed class DirectRoute : IDisposable
    {
        internal readonly BufferedWaveProvider Audio=new(WaveFormat.CreateIeeeFloatWaveFormat(48000,2))
            {BufferDuration=TimeSpan.FromMilliseconds(250),DiscardOnBufferOverflow=true};
        readonly WindowsController controller;
        readonly DirectServer server;
        readonly System.Threading.Tasks.Task pump;
        public bool Connected=>!pump.IsCompleted;
        public DirectRoute()
        {
            controller=new WindowsController();
            try {
                server=new DirectServer(new Microphone(Audio,Brand.Name)){RequireSystem=true};
                pump=System.Threading.Tasks.Task.Factory.StartNew(server.Run,
                    System.Threading.CancellationToken.None,System.Threading.Tasks.TaskCreationOptions.LongRunning,
                    System.Threading.Tasks.TaskScheduler.Default);
                pump.ContinueWith(t=>{_ = t.Exception;change.Set();},System.Threading.Tasks.TaskScheduler.Default);
                controller.Attach(server);
            }
            catch {Dispose();throw;}
        }
        public void Dispose()
        {
            try {controller.Dispose();}
            finally {server?.Dispose();Audio.ClearBuffer();}
        }
    }
    static DirectRoute route;
#endif

    static void Session(MMDeviceEnumerator devices, Notifications watch)
    {
        string selected = source;
        if (selected == "" && devices.HasDefaultAudioEndpoint(DataFlow.Capture, Role.Communications))
        {
            using var def = devices.GetDefaultAudioEndpoint(DataFlow.Capture, Role.Communications);
            if (Allowed(def)) selected = def.ID;
        }
        using var input = Find(devices, DataFlow.Capture, d => (selected == "" || d.ID == selected) && Allowed(d));
#if DIRECT_MIC
        if(!route.Connected)throw new InvalidOperationException("USB disconnected");
        MMDevice output=null;
        using var endpoint=Find(devices,DataFlow.Capture,LabCable);
#else
        using var output = Find(devices, DataFlow.Render, Cable);
        using var endpoint = Find(devices, DataFlow.Capture, Cable);
#endif
        watch.Input = input?.ID;
        watch.Output = output?.ID;
        watch.Endpoint = endpoint?.ID;
        mic = input == null ? "Sélectionner un micro" : EndpointNames.Read(input).Label;
#if DIRECT_MIC
        watch.Output=string.Empty;
        bool localOnly=endpoint==null;
#else
        bool localOnly = output == null || endpoint == null;
#endif
        if (localOnly && !Audition.Recording) { Report(missing); change.WaitOne(); return; }
        if (input == null) { Audition.Interrupt(); Report("Micro indisponible"); change.WaitOne(); return; }
        Setup();
        try { Stream(input, localOnly ? null : output,localOnly); }
        finally { CloseFx(); }
    }

    static void Stream(MMDevice input, MMDevice output,bool localOnly)
    {
        using var capture = new WasapiCapture(input, true, 20)
        { WaveFormat = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1) };
        var format = capture.WaveFormat;
        using var play = output == null ? null : new WasapiOut(output, AudioClientShareMode.Shared, true, 30);
        var pipe = new Pipe();
#if DIRECT_MIC
        if(!localOnly){route.Audio.ClearBuffer();pipe.queue=route.Audio;}
#endif
        using var failed = new ManualResetEvent(false);
        using var received = new ManualResetEvent(false);
        bool firstPacket = true;
        bool closing = false;
        object sync = new();
        void Failure()
        {
            lock (sync) if (!closing) failed.Set();
        }
        capture.DataAvailable += (_, e) =>
        {
            lock (sync)
            {
                if (closing) return;
                try
                {
                    pipe.Feed(e.Buffer, e.BytesRecorded, format);
                    if (firstPacket && e.BytesRecorded > 0) { firstPacket = false; received.Set(); }
                }
                catch { failed.Set(); }
            }
        };
        capture.RecordingStopped += (_, _) => Failure();
        if (play != null) play.PlaybackStopped += (_, _) => Failure();
        try
        {
            play?.Init(pipe.queue);
            play?.Play();
            capture.StartRecording();
            int start = WaitHandle.WaitAny(new WaitHandle[] { change, failed, received }, 5000);
            if (start == 0) return;
            if (start != 2) throw new InvalidOperationException("Aucun paquet audio");
            Report(localOnly ? "Essai local" : "Actif");
            var signals = localOnly ? new WaitHandle[] { change, failed, Audition.Idle } : new WaitHandle[] { change, failed };
            if (WaitHandle.WaitAny(signals) == 1)
                throw new InvalidOperationException("Flux interrompu");
        }
        finally
        {
            lock (sync) closing = true;
            capture.StopRecording();
            play?.Stop();
#if DIRECT_MIC
            route.Audio.ClearBuffer();
#endif
            Audition.Interrupt();
        }
    }

    static void Worker()
    {
        while (!quit)
        {
            try
            {
                using var devices = new MMDeviceEnumerator();
#if DIRECT_MIC
                using var current=new DirectRoute();
                route=current;
#endif
                var watch = new Notifications();
                System.Runtime.InteropServices.Marshal.ThrowExceptionForHR(devices.RegisterEndpointNotificationCallback(watch));
                try
                {
                    while (!quit)
                    {
                        Report("Connexion…");
                        Session(devices, watch);
                    }
                }
                finally { devices.UnregisterEndpointNotificationCallback(watch); }
            }
            catch (Exception)
            {
                Audition.Interrupt();
                Report("Audio indisponible");
                if (!quit) {
#if DIRECT_MIC
                    change.Reset();
                    if(!quit)change.WaitOne(10000);
#else
                    change.WaitOne(5000);
#endif
                }
            }
        }
    }
}
