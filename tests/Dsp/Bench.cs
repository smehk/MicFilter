using System;
using System.Diagnostics;
using NAudio.Wave;

internal static class Bench
{
    public static void Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--devices") Host.CompareDevices();
        else if (args.Length == 2 && args[0] == "--compare") Host.CompareAdaptive(args[1]);
        else if (args.Length == 1 && args[0] == "--residual") Host.CompareResidual();
        else Host.Benchmark();
    }
}

partial class Host
{
    public static void CompareDevices()
    {
        using var devices = new NAudio.CoreAudioApi.MMDeviceEnumerator();
        var all = devices.EnumerateAudioEndPoints(NAudio.CoreAudioApi.DataFlow.All, NAudio.CoreAudioApi.DeviceState.Active);
        int count = 0;
        var timer = new Stopwatch();
        var reference = new Stopwatch();
        foreach (var device in all)
        {
            using (device)
            {
                timer.Start();
                var names = EndpointNames.Read(device);
                timer.Stop();
                reference.Start();
                if (names.Label != device.FriendlyName || names.Interface != device.DeviceFriendlyName)
                    throw new Exception("Divergence de nom");
                reference.Stop();
                count++;
            }
        }
        Console.WriteLine($"{count} noms identiques, lecture directe {timer.ElapsedMilliseconds} ms, référence {reference.ElapsedMilliseconds} ms");
    }

    public static void Benchmark()
    {
        if (!legacyDsp) { CheckAudition(); CheckBypass(); }
        foreach (int v in new[] { 0, 20, 40, 60, 80, 100 })
        {
            level = v;
            Console.WriteLine($"{v} %");
            Setup();
            try { Test(); }
            finally { CloseFx(); }
        }

        level = 0;
        Setup();
        try
        {
            var pipe = new Pipe();
            var f = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
            var input = new byte[1920];
            var output = new byte[3840];
            var rng = new Random(1);
            for (int i = 0; i < 480; i++)
                BitConverter.TryWriteBytes(input.AsSpan(i * 4), .05f * ((float)rng.NextDouble() - .5f));

            var timer = new Stopwatch();
            for (int j = -100; j < 6000; j++)
            {
                if (j == 0) timer.Start();
                level = j % 200 < 100 ? 100 : 0;
                long before = GC.GetAllocatedBytesForCurrentThread();
                pipe.Feed(input, input.Length, f);
                pipe.queue.Read(output, 0, output.Length);
                if (j >= 0 && before != GC.GetAllocatedBytesForCurrentThread())
                    throw new Exception("Allocation gérée dans le traitement");
                if (j >= 0 && j % 100 == 99 && applied != level)
                    throw new Exception("Transition inachevée");
            }
            Console.WriteLine($"60 s hors ligne en {timer.ElapsedMilliseconds} ms, aucune allocation gérée détectée");
        }
        finally { CloseFx(); }
    }
    static void CheckBypass()
    {
        level = 100;
        Setup();
        try
        {
            var pipe = new Pipe();
            var f = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
            var rng = new Random(173);
            var signal = new float[48000];
            var input = new byte[8192 * 4];
            var output = new byte[8192 * 8];
            int t = 0;
            foreach (var (percent, length) in new[] {
                (100, 2345), (0, 8192), (80, 137), (0, 3), (40, 1440),
                (0, 1), (100, 6251), (0, 2048), (20, 1440) })
            {
                level = percent;
                for (int i = 0; i < length; i++)
                {
                    signal[t + i] = rng.NextSingle() - .5f;
                    BitConverter.TryWriteBytes(input.AsSpan(i * 4), signal[t + i]);
                }
                pipe.Feed(input, length * 4, f);
                pipe.queue.Read(output, 0, length * 8);
                if (t > 0)
                {
                    int raw = percent == 0 ? length : Math.Min(length, AlignmentSamples);
                    for (int i = 0; i < raw; i++)
                        if (BitConverter.ToSingle(output, i * 8) != signal[t + i - AlignmentSamples])
                            throw new Exception($"Rupture du son brut à {t+i}");
                }
                t += length;
            }
            Console.WriteLine("Son brut et reprise du filtre sans perte ni répétition");
        }
        finally { CloseFx(); }
    }
    static void CheckAudition()
    {
        level = 0;
        Setup();
        try
        {
            var pipe = new Pipe();
            var f = WaveFormat.CreateIeeeFloatWaveFormat(48000, 1);
            using var clip = Audition.Begin();
            var expected = new float[Audition.Length];
            var data = new byte[517 * 4];
            var output = new byte[data.Length * 2];
            var rng = new Random(137);
            for (int t = 0; t < expected.Length + 1440; t += 517)
            {
                for (int i = 0; i < 517; i++)
                {
                    float value = (rng.NextSingle() - .5f) * .1f;
                    if (t + i < expected.Length) expected[t + i] = value;
                    BitConverter.TryWriteBytes(data.AsSpan(i * 4), value);
                }
                pipe.Feed(data, data.Length, f);
                pipe.queue.Read(output, 0, output.Length);
            }
            if (!clip.Ready || !expected.AsSpan().SequenceEqual(clip.Before) ||
                !expected.AsSpan().SequenceEqual(clip.After))
                throw new Exception("Écart sur l'écoute comparative à 0 %");
            Console.WriteLine("Écoute comparative à 0 % alignée, 240000 échantillons identiques");
        }
        finally { CloseFx(); }
    }
}


