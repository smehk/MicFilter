using System;
using System.Threading;

partial class Host
{
    // One audio producer, one UI consumer. Only the outgoing peak crosses threads.
    static class LevelMeter
    {
        static int peak;
        public static volatile bool Enabled;

        public static void Enable(bool on)
        {
            Enabled=false;
            Interlocked.Exchange(ref peak,0);
            Enabled=on;
        }

        // Clipped, finite, dual-mono samples. Round only the extrema to USB PCM16.
        public static void Observe(ReadOnlySpan<float> stereo)
        {
            if (!Enabled) return;
            float low = 0, high = 0;
            for (int i = 0; i < stereo.Length; i += 2)
            {
                low = Math.Min(low, stereo[i]);
                high = Math.Max(high, stereo[i]);
            }
            int value = Math.Max((int)MathF.Round(-low * 32768),
                Math.Min(32767, (int)MathF.Round(high * 32768)));
            int old;
            do {
                old = Volatile.Read(ref peak);
                if (old >= value) return;
            } while (Interlocked.CompareExchange(ref peak, value, old) != old);
        }

        public static float Take() => Interlocked.Exchange(ref peak, 0) / 32768f;

        // Visual floor only. Never gate the microphone.
        public static float Scale(float peak) => peak <= .001f ? 0 : Math.Clamp(1 + MathF.Log10(peak) / 3, 0, 1);
    }
}
