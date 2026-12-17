using System;
using System.Drawing;
using System.Windows.Forms;
using NAudio.CoreAudioApi;
using NAudio.Wave;

partial class Host
{
    // VoiceMeeter Input is a render endpoint. Never relax capture filtering.
    static bool MixerPlayback(DataFlow flow, string deviceInterface) =>
        flow == DataFlow.Render &&
        deviceInterface.StartsWith("VB-Audio Voicemeeter ", StringComparison.OrdinalIgnoreCase);

    static bool CanReplay(MMDevice device) =>
        device.State == DeviceState.Active && device.DataFlow == DataFlow.Render &&
        !LabCable(device) && !VbCable(device) &&
        (Allowed(device) || MixerPlayback(device.DataFlow, EndpointNames.Read(device).Interface));

    sealed class VoiceTest : UserControl
    {
        readonly Button record, before, after;
        readonly System.Windows.Forms.Timer tick = new() { Interval = 100 };
        readonly bool preview;
        Audition.Clip clip;
        WasapiOut player;
        MMDevice output;
        Button playing;
        long deadline;
        bool ready;
        int error;
        int D(int n) => (int)Math.Round(n * DeviceDpi / 96f);

        public VoiceTest(bool sample = false)
        {
            preview = sample;
            DoubleBuffered = true;
            AutoScaleMode = AutoScaleMode.None;
            BackColor = Graphite;
            ForeColor = ivory;
            Size = new Size(360, 102);
            Button Add(Action action)
            {
                var button = new Button
                {
                    Cursor = Cursors.Hand, FlatStyle = FlatStyle.Flat,
                    BackColor = Color.FromArgb(50,51,53),
                    UseMnemonic = false, TabStop = true,
                    AutoEllipsis = true, Font = new Font("Segoe UI", 9.5f)
                };
                button.FlatAppearance.BorderSize = 0;
                button.Click += (_, _) => { if (!preview) action(); };
                button.Disposed += (_, _) => button.Font.Dispose();
                Controls.Add(button);
                return button;
            }
            record = Add(Record);
            record.BackColor = ivory;
            record.ForeColor = BackColor;
            before = Add(() => Play(before));
            after = Add(() => Play(after));
            tick.Tick += (_, _) => UpdateState();
            VisibleChanged += (_, _) => { if (!Visible && !Disposing && !IsDisposed) ClearClip(); };
            Translate();
            PerformLayout();
        }

        protected override void OnLayout(LayoutEventArgs e)
        {
            base.OnLayout(e);
            if (after == null) return;
            int gap = D(8), w = Math.Max(1, (Width - 2 * gap) / 3);
            record.SetBounds(0, D(41), w, D(38));
            before.SetBounds(w + gap, D(41), w, D(38));
            after.SetBounds(2 * (w + gap), D(41), Math.Max(1, Width - 2 * (w + gap)), D(38));
        }

        public void Translate()
        {
            AccessibleName = L(5);
            record.Text = L(ready ? 10 : clip == null ? 6 : 9);
            before.Enabled = after.Enabled = ready || preview;
            before.Text = L(playing == before ? 11 : 7);
            after.Text = L(playing == after ? 11 : 8);
            Invalidate();
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            OrbitText(e.Graphics, L(5), new Rectangle(0, D(6), D(196), D(26)), D(15), ivory, false, true, true);
            string info = error != 0 ? L(error) : playing != null ? L(playing == before ? 12 : 13)
                : clip != null && !ready ? $"{Math.Min(5, clip.Position / 48000d):0.0} / 5 s"
                : ready ? $"{clip.Percent} %" : "5 s";
            using var font = new Font("Segoe UI", D(12), FontStyle.Regular, GraphicsUnit.Pixel);
            TextRenderer.DrawText(e.Graphics, info, font, new Rectangle(D(196), D(6), Math.Max(1, Width - D(196)), D(26)),
                error == 0 ? Color.FromArgb(187, 187, 194) : Color.Wheat,
                TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding |
                TextFormatFlags.EndEllipsis | TextFormatFlags.SingleLine | TextFormatFlags.NoPrefix);
        }

        void Record()
        {
            bool cancel = clip != null && !ready;
            ClearClip();
            if (cancel) return;
            if (status != "Actif" && status != missing && status != "Essai local")
            {
                error = 30;
                Invalidate();
                return;
            }
            try { clip = Audition.Begin(); }
            catch (InvalidOperationException) { error = 32; Invalidate(); return; }
            deadline = Environment.TickCount64 + 9000;
            tick.Start();
            Translate();
        }

        void UpdateState()
        {
            if (clip == null) return;
            if (clip.Discarded || Environment.TickCount64 >= deadline)
            {
                bool interrupted = !ready;
                ClearClip();
                if (interrupted) { error = 32; Invalidate(); }
            }
            else if (!ready && clip.Ready)
            {
                ready = true;
                deadline = Environment.TickCount64 + 60000;
                Translate();
            }
            else if (!ready) Invalidate();
        }

        void Play(Button button)
        {
            bool stop = button == playing;
            StopPlayback();
            error = 0;
            if (stop || clip?.Ready != true || Environment.TickCount64 >= deadline)
            {
                UpdateState();
                Translate();
                return;
            }
            try
            {
                using var devices = new MMDeviceEnumerator();
                output = devices.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia);
                if (!CanReplay(output)) throw new InvalidOperationException();
                var sound = new WasapiOut(output, AudioClientShareMode.Shared, true, 50);
                player = sound;
                playing = button;
                sound.PlaybackStopped += (_, e) =>
                {
                    if (player != sound || IsDisposed) return;
                    StopPlayback();
                    if (e.Exception != null) error = 31;
                    Translate();
                };
                sound.Init(new Audition.Replay(button == before ? clip.Before : clip.After));
                sound.Play();
            }
            catch (Exception)
            {
                StopPlayback();
                error = 31;
            }
            Translate();
        }

        void StopPlayback()
        {
            var sound = player;
            player = null;
            playing = null;
            try { sound?.Dispose(); }
            catch (Exception) { }
            output?.Dispose();
            output = null;
        }

        public void ClearClip()
        {
            tick.Stop();
            StopPlayback();
            clip?.Dispose();
            clip = null;
            ready = false;
            error = 0;
            Translate();
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && !IsDisposed)
            {
                ClearClip();
                tick.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
