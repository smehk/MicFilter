using System;
using System.IO;
using System.Runtime.InteropServices;
using NAudio.Wave;

partial class Host
{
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
