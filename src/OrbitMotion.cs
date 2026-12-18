using System;
using System.Drawing;
using System.Windows.Forms;
using System.Diagnostics;

partial class Host
{
    [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint="SystemParametersInfoW")]
    static extern bool ClientSetting(uint action, uint size, out int enabled, uint flags);
    static bool MotionAllowed => !previewing && !SystemInformation.HighContrast &&
        ClientSetting(0x1042, 0, out int enabled, 0) && enabled != 0;
    static readonly Color Graphite = Color.FromArgb(29,30,32);
    static void OrbitText(Graphics g, string text, Rectangle r, float px, Color color,
        bool center=false, bool bold=false, bool geometric=false)
    {
        using var font = new Font(geometric ? "Century Gothic" : "Segoe UI", px,
            bold ? FontStyle.Bold : FontStyle.Regular, GraphicsUnit.Pixel);
        var flags = TextFormatFlags.NoPadding | TextFormatFlags.SingleLine | TextFormatFlags.VerticalCenter |
            TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis;
        TextRenderer.DrawText(g, text, font, r, color, flags | (center ? TextFormatFlags.HorizontalCenter : TextFormatFlags.Left));
    }
    partial class Panel4
    {
        readonly Timer transition = new() { Interval=15 };
        float rawAmount = level == 0 ? 1 : 0, rawTarget = level == 0 ? 1 : 0;
        float switchAmount, rawStart, switchStart;
        int slide, slideStart;
        long transitionStart;
        static Color Blend(Color a, Color b, float t) => Color.FromArgb(
            (int)MathF.Round(a.R+(b.R-a.R)*t),(int)MathF.Round(a.G+(b.G-a.G)*t),(int)MathF.Round(a.B+(b.B-a.B)*t));

        void StartTransition(bool page)
        {
            rawTarget = level == 0 ? 1 : 0;
            if (!Visible || !MotionAllowed)
            {
                FinishTransition();
                return;
            }
            if (page) switchAmount = startup ? 1 : 0;
            rawStart = rawAmount;
            switchStart = switchAmount;
            slideStart = page ? 12 : slide;
            transitionStart = Stopwatch.GetTimestamp();
            AdvanceTransition();
            transition.Start();
        }
        void OffsetPage(int offset)
        {
            if (slide == offset) return;
            slide = offset;
            voice.Top = Px(244+slide);
            Controls[0].Top = Px((skin == 0 ? 74 : 60)+slide);
        }
        void AdvanceTransition()
        {
            double t = Stopwatch.GetElapsedTime(transitionStart).TotalMilliseconds/145;
            if (t >= 1 || !Visible) { FinishTransition(); Invalidate(); return; }
            float left=(float)Math.Pow(1-t,3);
            float target=startup ? 1 : 0;
            switchAmount=target+(switchStart-target)*left;
            rawAmount=rawTarget+(rawStart-rawTarget)*left;
            OffsetPage((int)Math.Round(slideStart*left));
            Invalidate();
        }
        void FinishTransition()
        {
            transition.Stop();
            OffsetPage(0);
            rawAmount = rawTarget = level == 0 ? 1 : 0;
            switchAmount = startup ? 1 : 0;
        }
    }
}
