using System;
using System.IO;
using System.Runtime.InteropServices;
using NAudio.Wave;

partial class Host
{
    // SAPI writes synthetic speech directly to RAM. No device is opened.
    public static void CompareResidual()
    {
        if (legacyDsp || Environment.GetEnvironmentVariable("MICFILTER_DSP_160") == "1")
            throw new InvalidOperationException("Désactiver les options de compatibilité DSP.");
        dynamic speaker = Activator.CreateInstance(Type.GetTypeFromProgID("SAPI.SpVoice", true));
        dynamic stream = Activator.CreateInstance(Type.GetTypeFromProgID("SAPI.SpMemoryStream", true));
        stream.Format.Type = 38; // SAFT48kHz16BitMono
        speaker.AudioOutputStream = stream;
        speaker.Speak("Paris, petit café, test du microphone.");
        byte[] pcm = stream.GetData();
        var samples = MemoryMarshal.Cast<byte, short>(pcm).ToArray();
        int first = Array.FindIndex(samples, s => Math.Abs((int)s) > 100);
        int last = Array.FindLastIndex(samples, s => Math.Abs((int)s) > 100);
        if (last - first < 4800) throw new Exception("Voix SAPI inutilisable");

        const int frame = 480, start = 50 * frame;
        int end = start + last - first + 1;
        foreach (float scale in new[] { 1f, .1f })
        {
            float[] input = new float[end + 48 * frame];
            var random = new Random(160);
            for (int i = 0; i < input.Length; i++)
            {
                double fan = .003 * Math.Sin(Math.Tau * i / 480) + .004 * (random.NextDouble() - .5);
                input[i] = (float)fan;
                if (i >= start && i < end) input[i] += samples[first + i - start] * scale / 32768f;
            }
            foreach (int value in new[] { 0, 20, 40, 60, 80, 100 })
            {
                level = value;
                float[] old = RunResidual(input, false), current = RunResidual(input, true);
                if (value == 0 && !old.AsSpan().SequenceEqual(current)) throw new Exception("Son brut altéré");
                int lost = 0;
                for (int i = start; i + frame <= end; i += frame)
                    if (Power(old,i,frame) > 0 && Power(current,i,frame) == 0) lost++;

                string Reduction(int offset, int length)
                {
                    double a = Power(old, offset, length), b = Power(current, offset, length);
                    if (a == 0) return "déjà muet";
                    double change = 1 - Math.Sqrt(b/a);
                    if (!double.IsFinite(change) || change < -.0001 || change > .0015 * value + .0001)
                        throw new Exception("Atténuation hors limites");
                    return $"{100 * change:F3}%";
                }
                int tail = end + 2 * frame;
                Console.WriteLine($"voix x{scale} niveau={value} début50ms={Reduction(start,5*frame)} voix+bruit={Reduction(start,end-start)} ventilateur={Reduction(tail,15*frame)} RMS initial={Math.Sqrt(Power(old,tail,15*frame)/(15*frame)):G5} blocs perdus={lost}");
                if (lost != 0) throw new Exception("Nouvelle coupure");
            }
        }
    }

    static double Power(float[] data, int start, int count)
    {
        double sum = 0;
        foreach (float x in data.AsSpan(start, count)) sum += x * x;
        return sum;
    }

    static float[] RunResidual(float[] data, bool enhance)
    {
        Setup();
        try
        {
            var pipe = new Pipe(false, enhance);
            var format = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
            byte[] input = new byte[1920], output = new byte[3840];
            float[] result = new float[data.Length];
            for (int i = 0; i + 480 <= data.Length; i += 480)
            {
                MemoryMarshal.AsBytes(data.AsSpan(i,480)).CopyTo(input);
                pipe.Feed(input, input.Length, format);
                pipe.queue.Read(output, 0, output.Length);
                if (i < AlignmentSamples) continue;
                for (int j = 0; j < 480; j++)
                    result[i - AlignmentSamples + j] = BitConverter.ToSingle(output, 8 * j);
            }
            return result;
        }
        finally { CloseFx(); }
    }

    public static void CompareAdaptive(string sample)
    {
        if (legacyDsp) throw new InvalidOperationException("Désactiver RNNOISE_LEGACY_DSP pour le comparatif.");
        var audio = MemoryMarshal.Cast<byte, float>(File.ReadAllBytes(sample)).ToArray();
        if (audio.Length < 48000) throw new ArgumentException("Fichier f32le mono 48 kHz, durée minimale 1 s");
        level = 100;
        foreach (string scenario in new[] { "normal", "faible", "bruit", "impulsions", "ronflement" })
        {
            foreach (bool enabled in new[] { false, true })
            {
                Setup();
                try
                {
                    var pipe = new Pipe(enabled);
                    var format = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
                    var input = new byte[1920];
                    var output = new byte[3840];
                    var random = new Random(1);
                    int blank = 0, active = 0;
                    double energy = 0;
                    float gain = scenario switch { "normal" => 1f, "faible" => .01f, _ => 0f };
                    for (int offset = 0; offset + 480 <= audio.Length; offset += 480)
                    {
                        for (int i = 0; i < 480; i++)
                        {
                            int t = offset + i;
                            double noise = .001 * (random.NextDouble() - .5);
                            if (scenario == "impulsions") noise += .08 * Math.Exp(-(t % 7200) / 96d) * (random.NextDouble() - .5);
                            if (scenario == "ronflement") noise += .004 * Math.Sin(Math.PI * 2 * t / 480) * (1 + .7 * Math.Sin(t / 12000d));
                            BitConverter.TryWriteBytes(input.AsSpan(i * 4), audio[t] * gain + (float)noise);
                        }
                        pipe.Feed(input, input.Length, format);
                        pipe.queue.Read(output, 0, output.Length);
                        if (offset < 1440) continue;
                        double dry = 0, wet = 0;
                        for (int i = 0; i < 480; i++)
                        {
                            dry += Math.Pow(audio[offset + i - 1440] * gain, 2);
                            wet += Math.Pow(BitConverter.ToSingle(output, i * 8), 2);
                        }
                        if (!double.IsFinite(wet)) throw new Exception("Sortie invalide");
                        energy += wet;
                        if (dry > .00001 * gain * gain * 480)
                        {
                            active++;
                            if (wet == 0) blank++;
                        }
                    }
                    Console.WriteLine($"{scenario} adaptatif={enabled} muets={blank}/{active} énergie={energy:G8}");
                }
                finally { CloseFx(); }
            }
        }
    }
}
