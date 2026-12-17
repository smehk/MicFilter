using System;
using System.Threading;
using NAudio.Wave;

partial class Host
{
    // No history before the user presses Record. Only one recording can own the tap.
    static class Audition
    {
        public const int Length = 5 * 48000;
        static Clip current;
        public static readonly ManualResetEvent Idle = new(true);
        public static bool Recording => Volatile.Read(ref current) != null;

        public static Clip Begin()
        {
            var clip = new Clip();
            Idle.Reset();
            if (Interlocked.CompareExchange(ref current, clip, null) != null)
                throw new InvalidOperationException("Essai en cours");
            if (status == missing) change.Set();
            return clip;
        }

        public static void Feed(float[] dry, float[] wet, int count)
            => Volatile.Read(ref current)?.Append(dry, wet, count);

        public static void Interrupt() => Volatile.Read(ref current)?.Dispose();

        public sealed class Clip : IDisposable
        {
            internal readonly float[] Before = new float[Length], After = new float[Length];
            const int delay = AlignmentSamples;
            readonly object gate = new();
            public readonly int Percent = level;
            public readonly string Source = source;
            public volatile int Position;
            public volatile bool Ready, Discarded;

            public void Append(float[] dry, float[] wet, int count)
            {
                lock (gate)
                {
                    if (Discarded || Ready) return;
                    if (Percent != level || Source != source) { Dispose(); return; }
                    int pos = Position;
                    int end = Math.Min(pos + count, Length + delay);
                    if (pos < Length) Array.Copy(dry, 0, Before, pos, Math.Min(end, Length) - pos);
                    // Ignore filtered samples belonging to sound from before the click.
                    int from = Math.Max(pos, delay);
                    if (end > from) Array.Copy(wet, from - pos, After, from - delay, end - from);
                    Position = end;
                    if (end == Length + delay) { Ready = true; Detach(); }
                }
            }

            void Detach()
            {
                if (Interlocked.CompareExchange(ref current, null, this) == this) Idle.Set();
            }

            public void Dispose()
            {
                lock (gate)
                {
                    Discarded = true;
                    Ready = false;
                    Detach();
                    Array.Clear(Before);
                    Array.Clear(After);
                }
            }
        }

        // Identical gain and short edge fades for both tracks. No file or WAV encoder.
        public sealed class Replay : IWaveProvider
        {
            readonly float[] samples;
            int position;
            public WaveFormat WaveFormat { get; } = WaveFormat.CreateIeeeFloatWaveFormat(48000, 2);
            public Replay(float[] values) => samples = values;
            public int Read(byte[] buffer, int offset, int count)
            {
                int frames = Math.Min(count / 8, samples.Length - position);
                var output = System.Runtime.InteropServices.MemoryMarshal.Cast<byte, float>(buffer.AsSpan(offset, frames * 8));
                for (int i = 0; i < frames; i++, position++)
                {
                    float value = samples[position];
                    float fade = Math.Min(240, Math.Min(position, samples.Length - 1 - position)) / 240f;
                    output[2*i] = output[2*i+1] = float.IsFinite(value) ? Math.Clamp(value, -1, 1) * fade : 0f;
                }
                return frames * 8;
            }
        }
    }
}
