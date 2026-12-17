using System;

partial class Host
{
    // Experimental. Adapt only the VAD decision, never the input gain.
    sealed class Adaptive
    {
        const int Frame = 480;
        public int Remaining { get; private set; } = Frame;
        double energy, peak, floor;
        int consecutive, hang;
        bool sensitive;

        public void Observe(ReadOnlySpan<float> samples)
        {
            foreach (float value in samples)
            {
                double square = (double)value * value;
                energy += square;
                peak = Math.Max(peak, square);
            }
            Remaining -= samples.Length;
            if (Remaining != 0) return;

            double power = energy / Frame;
            if (!double.IsFinite(power)) power = 0;
            // Estimate the quiet floor faster on falls than rises. Ignore
            // strong peaks and require 20 ms above it before easing the gate.
            if (floor == 0) floor = Math.Max(power, 1e-10);
            floor += (power - floor) * (power < floor ? .35 : .003);
            bool quietVoice = power > Math.Max(2 * floor, 1e-8) &&
                power < .0004 && peak > 3 * power && peak < 25 * power;
            consecutive = quietVoice ? Math.Min(consecutive + 1, 2) : 0;
            hang = consecutive == 2 ? 10 : Math.Max(0, hang - 1);
            if (power >= .0004 || peak > 40 * power) hang = 0;
            if (sensitive != (hang > 0))
            {
                sensitive = hang > 0;
                Param(0, sensitive ? .25f : .50f);
            }
            energy = peak = 0;
            Remaining = Frame;
        }
    }
}



