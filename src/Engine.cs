using System;
using System.Threading;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using NAudio.Wave;
using NAudio.CoreAudioApi;
using NAudio.CoreAudioApi.Interfaces;
unsafe partial class Host
{
    static volatile bool quit;
    static volatile string status = "Connexion…", source = "", mic = "Sélectionner un micro";

    static AutoResetEvent change = new(false);
    static string config => Path.ChangeExtension(settings, "mic");
    static volatile int level = 100;
    // Keep one timeline across bypass and wet mode. Removing these 30 ms
    // on a toggle would drop the start of a word or repeat audio on return.
    const int AlignmentSamples = 1440;
    static float applied;
    static readonly bool legacyDsp = Environment.GetEnvironmentVariable("RNNOISE_LEGACY_DSP") == "1";
    // One module for the process lifetime. Each capture session owns a fresh VST instance.
    static nint dll;
    static byte* fx;
    static delegate* unmanaged<byte*, float**, float**, int, void> process;
    [UnmanagedCallersOnly] static nint Ask(nint a, int op, int i, nint v, nint p, float f) => op switch { 1 => 2400, 16 => 48000, 17 => 8192, _ => 0 };
    static void Dispatch(int op, int v = 0, float f = 0) => ((delegate* unmanaged<byte*, int, int, nint, nint, float, nint>)(*(nint*)(fx + 8)))(fx, op, 0, v, 0, f);
    static void Init()
    {
        if (dll == 0) dll = NativeLibrary.Load(Path.Combine(AppContext.BaseDirectory, "rnnoise_mono.dll"));
        var entry = (delegate* unmanaged<delegate* unmanaged<nint, int, int, nint, nint, float, nint>, byte*>)NativeLibrary.GetExport(dll, "VSTPluginMain");
        fx = entry(&Ask);
        // Werman mono v1.22 exposes two VST pins per direction but runs one RNNoise state.
        if (fx == null || *(int*)fx != 0x56737450 || *(int*)(fx + 44) < 4 || *(int*)(fx + 48) != 2 || *(int*)(fx + 52) != 2) throw new Exception("VST incompatible");
        process = (delegate* unmanaged<byte*, float**, float**, int, void>)(*(nint*)(fx + 120));
        if (process == null) throw new Exception("VST incompatible");
        Dispatch(0); Dispatch(10, 0, 48000); Dispatch(11, 8192); Dispatch(12, 1); Dispatch(71);
    }
    static void Param(int i, float v) => ((delegate* unmanaged<byte*, int, float, void>)(*(nint*)(fx + 24)))(fx, i, v);
    static void Setup()
    {
        Init();
        // Seuil de voix élevé : presque rien ne passe entre les mots.
        Param(0, legacyDsp ? .68f : .95f);
        // Werman defaults: 200 ms hold, no additional look-ahead, aligned dry/wet mix.
        applied = level;
        Param(3, applied / 100f);
    }
    static void CloseFx() { Dispatch(72); Dispatch(12, 0); Dispatch(1); fx = null; }
    static bool VbCable(MMDevice d) => EndpointNames.Read(d).Interface.Equals("VB-Audio Virtual Cable", StringComparison.OrdinalIgnoreCase) || EndpointNames.Read(d).Label.EndsWith("(VB-Audio Virtual Cable)", StringComparison.OrdinalIgnoreCase);
    static bool Allowed(MMDevice d) => !VbCable(d) && !LabCable(d) && !EndpointNames.Read(d).Label.Contains("Voicemeeter", StringComparison.OrdinalIgnoreCase) && !EndpointNames.Read(d).Label.Contains("VB-Audio", StringComparison.OrdinalIgnoreCase);
    class Pipe
    {
        readonly float[] dryDelay = new float[AlignmentSamples];
        int dryHead, warmup;
        float attenuation;
        readonly bool enhance;
        public bool Enhanced => enhance;
        readonly Adaptive adaptive;
        public Pipe() : this(Environment.GetEnvironmentVariable("RNNOISE_ADAPTIVE") == "1") { }
        public Pipe(bool enableAdaptive, bool enhanceResidual = true)
        {
            enhance = enhanceResidual && !legacyDsp && Environment.GetEnvironmentVariable("MICFILTER_DSP_160") != "1";
            if (enableAdaptive && !legacyDsp) adaptive = new Adaptive();
        }
        float[] x = new float[8192], y = new float[8192], z = new float[8192];
        byte[] bytes = new byte[8192 * 8];
        public BufferedWaveProvider queue = new(WaveFormat.CreateIeeeFloatWaveFormat(48000, 2)) { BufferDuration = TimeSpan.FromMilliseconds(250), DiscardOnBufferOverflow = true };
        double pos; float prev;
        public void Feed(byte[] data, int size, WaveFormat f)
        {
            if (!legacyDsp && f.BitsPerSample == 32 && f.SampleRate == 48000 && f.Channels == 1)
            {
                var remaining = MemoryMarshal.Cast<byte, float>(data.AsSpan(0, size));
                while (!remaining.IsEmpty)
                {
                    int count = Math.Min(remaining.Length, x.Length);
                    remaining[..count].CopyTo(x);
                    remaining = remaining[count..];
                    Push(count);
                }
                return;
            }
            int n = 0; double step = f.SampleRate / 48000d;
            for (int i = 0; i < size; i += f.BlockAlign)
            {
                float sample = f.BitsPerSample == 32 ? BitConverter.ToSingle(data, i) : BitConverter.ToInt16(data, i) / 32768f;
                while (pos < 1) { x[n++] = prev + (sample - prev) * (float)pos; pos += step; if (n == 8192) { Push(n); n = 0; } }
                prev = sample; pos -= 1;
            }
            if (n > 0) Push(n);
        }
        void Push(int n)
        {
            fixed (float* a = x, b = y, c = z) fixed (byte* buf = bytes)
            {
                float** ins = stackalloc float*[2]; float** outs = stackalloc float*[2];
                // Ramp a 20-point step over 20 ms, independent of WASAPI packet size.
                int target = level;
                if (target == 0)
                {
                    // Keep only the raw signal path. No denoiser or VAD callbacks.
                    if (applied != 0) { applied = 0; Param(3, 0); }
                    warmup = AlignmentSamples;
                    attenuation = 0;
                }
                for (int offset = 0; offset < n;)
                {
                    if (target == 0) break;
                    int count = n - offset;
                    if (adaptive != null) count = Math.Min(count, adaptive.Remaining);
                    if (warmup > 0) count = Math.Min(count, warmup);
                    else if (target != applied)
                    {
                        if (!legacyDsp) count = Math.Min(96, count);
                        float step = legacyDsp ? 10f : count / 48f;
                        applied += Math.Clamp(target - applied, -step, step);
                        Param(3, applied / 100f);
                    }
                    adaptive?.Observe(x.AsSpan(offset, count));
                    ins[0] = ins[1] = a + offset; outs[0] = b + offset; outs[1] = c + offset;
                    process(fx, ins, outs, count);
                    // Discard pre-bypass VST history while it refills.
                    if (warmup > 0)
                    {
                        ReadDry(offset, count);
                        warmup -= count;
                    }
                    else if (enhance) ReduceResidual(offset, count);
                    else RememberDry(offset, count);
                    offset += count;
                }
                if (target == 0) ReadDry(0, n);
                float* p = (float*)buf;
                for (int i = 0; i < n; i++) p[i * 2] = p[i * 2 + 1] = float.IsFinite(b[i]) ? Math.Clamp(b[i], -1f, 1f) : 0f;
                LevelMeter.Observe(new ReadOnlySpan<float>(p, n * 2));
                Audition.Feed(x, y, n);
            }
            if (queue.BufferedDuration.TotalMilliseconds > 130) queue.ClearBuffer();
            queue.AddSamples(bytes, 0, n * 8);
        }

        void ReadDry(int start, int count)
        {
            for (int i = start; i < start + count; i++)
            {
                y[i] = dryDelay[dryHead];
                dryDelay[dryHead] = x[i];
                if (++dryHead == AlignmentSamples) dryHead = 0;
            }
        }

        // Werman mixes the aligned dry and denoised signals. Estimate the
        // denoised energy without dividing by the mix during a fade-in.
        void ReduceResidual(int start, int count)
        {
            float mix = applied * .01f;
            while (count > 0)
            {
                int part = Math.Min(96, Math.Min(count, AlignmentSamples - dryHead));
                double rawPower = 0, filteredPower = 0;
                for (int i = 0; i < part; i++)
                {
                    float dry = dryDelay[dryHead + i];
                    float filtered = y[start + i] - (1 - mix) * dry;
                    rawPower += dry * dry;
                    filteredPower += filtered * filtered;
                    dryDelay[dryHead + i] = x[start + i];
                }
                // Only reinforce suppression where RNNoise already removed most
                // of the signal. Recover in 2 ms, ease into reduction over 10 ms.
                double reference = rawPower * mix * mix;
                float confidence = reference > 1e-14 && double.IsFinite(filteredPower)
                    ? (float)Math.Clamp((.45 - filteredPower / reference) / .25, 0, 1) : 0;
                float target = .15f * mix * confidence;
                float step = Math.Clamp((target - attenuation) / part, -.15f / 96, .15f / 480);
                for (int i = 0; i < part; i++)
                {
                    attenuation += step;
                    y[start + i] *= 1 - attenuation;
                }
                dryHead = (dryHead + part) % AlignmentSamples;
                start += part;
                count -= part;
            }
        }

        void RememberDry(int start, int count)
        {
            while (count > 0)
            {
                int part = Math.Min(count, AlignmentSamples - dryHead);
                x.AsSpan(start, part).CopyTo(dryDelay.AsSpan(dryHead));
                dryHead = (dryHead + part) % AlignmentSamples;
                start += part;
                count -= part;
            }
        }
    }
    static void Test()
    {
        var pipe = new Pipe(); var f = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
        byte[] input = new byte[480 * 4], output = new byte[480 * 8]; Random rng = new(1); double sum = 0;
        LevelMeter.Enable(true);
        int latency = -1;
        for (int j = 0; j < 100; j++)
        {
            for (int i = 0; i < 480; i++) BitConverter.TryWriteBytes(input.AsSpan(i * 4), .05f * ((float)rng.NextDouble() - .5f));
            if (j == 0) BitConverter.TryWriteBytes(input.AsSpan(), .75f);
            pipe.Feed(input, input.Length, f); pipe.queue.Read(output, 0, output.Length);
            var peak = LevelMeter.Take();
            int maximum = 0;
            for (int i = 0; i < 480; i++)
            {
                float value = BitConverter.ToSingle(output, i * 8);
                if (!float.IsFinite(value) || Math.Abs(value) > 1 || value != BitConverter.ToSingle(output, i * 8 + 4)) throw new Exception("Sortie audio invalide");
                maximum = Math.Max(maximum,Math.Abs(Math.Clamp((int)MathF.Round(value * 32768), -32768, 32767)));
                if (value == .75f) latency = j * 480 + i;
            }
            if (peak != maximum / 32768f || (level == 0 && j == 3 && peak != .75f) ||
                (level == 100 && j > 49 && LevelMeter.Scale(peak) != 0))
                throw new Exception("Meter alignment "+level+" / "+j);
            if (j > 49) for (int i = 0; i < 480; i++) sum += Math.Pow(BitConverter.ToSingle(output, i * 8), 2);
        }
        if (level == 0)
        {
            Console.WriteLine("Délai brut (échantillons) " + latency);
            if (latency != (legacyDsp ? 1441 : 1440)) throw new Exception("Délai VST");
        }
        LevelMeter.Enable(false);
        double rms = Math.Sqrt(sum / 24000);
        Console.WriteLine("RMS " + rms);
        double residual = pipe.Enhanced ? 1 - .15 * level / 100d : 1;
        if (Math.Abs(rms - residual * (1 - level / 100d) * .05 / Math.Sqrt(12)) > .0003) throw new Exception("Mix VST");
    }
}
