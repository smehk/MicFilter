using System;
using System.IO;
using System.Threading;
using System.Runtime.InteropServices;
using NAudio.Wave;

// Référence C# pour le portage Rust : même découpage que rust/src/bin/dsp-dump.rs.
partial class Host
{
    public static void ParityDump(string input, string output, int rate, int channels, int bits)
    {
        var format = bits == 32 ? WaveFormat.CreateIeeeFloatWaveFormat(rate, channels) : new WaveFormat(rate, bits, channels);
        byte[] data = File.ReadAllBytes(input);
        int[] sizes = { 480, 441, 960, 17, 2400, 2000, 1, 480 }, levels = { 100, 100, 60, 0, 0, 40, 100, 20 };
        level = 100;
        Setup();
        var pipe = new Pipe();
        using var result = File.Create(output);
        var buffer = new byte[1 << 20];
        for (int at = 0, k = 0; at < data.Length; k++)
        {
            int length = Math.Min(sizes[k % sizes.Length] * format.BlockAlign, data.Length - at);
            level = levels[(k / 37) % levels.Length];
            pipe.Feed(data.AsSpan(at, length).ToArray(), length, format);
            while (pipe.queue.BufferedBytes > 0)
            {
                int read = pipe.queue.Read(buffer, 0, Math.Min(buffer.Length, pipe.queue.BufferedBytes));
                result.Write(buffer, 0, read);
            }
            at += length;
        }
        CloseFx();
    }
}

static class Parity
{
    static void Main(string[] a)
    {
        if (a[0] == "usb") Usb();
        else Host.ParityDump(a[0], a[1], int.Parse(a[2]), int.Parse(a[3]), int.Parse(a[4]));
    }

    // Serveur seul, sans pilote : chaque ligne lue pousse la même rampe que usb-serve.rs.
    static void Usb()
    {
        var queue = new BufferedWaveProvider(WaveFormat.CreateIeeeFloatWaveFormat(48000, 2))
        { BufferDuration = TimeSpan.FromMilliseconds(250), DiscardOnBufferOverflow = true };
        var server = new DirectServer(new Microphone(queue, "MicFilter"));
        Console.WriteLine(server.Bus + " " + server.Port);
        new Thread(() =>
        {
            while (Console.ReadLine() != null)
            {
                var ramp = new float[9600];
                for (int i = 0; i < 4800; i++) ramp[2 * i] = ramp[2 * i + 1] = (i / 2000f) - 1.1f;
                queue.AddSamples(MemoryMarshal.AsBytes(ramp.AsSpan()).ToArray(), 0, ramp.Length * 4);
                Console.WriteLine("ok");
            }
        }) { IsBackground = true }.Start();
        server.Run();
    }
}
