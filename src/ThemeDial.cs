using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;

partial class Host
{
    sealed partial class Slider
    {
        // The native artwork is rendered at 2x the 680 x 504 design grid.
        const float SceneHeight = 238f / .75f;
        int Skin => (Parent as Panel4)?.skin ?? 0;
        PointF Logical(Point p) => new(p.X * 680f / Math.Max(1, Width),
            80 + p.Y * SceneHeight / Math.Max(1, Height));

        bool LinearLevel(Point point)
        {
            if (Skin >= 4) return VerticalLevel(point);
            var p = Logical(point);
            bool blade = Skin == 3;
            if (!dragging && !(blade ? new RectangleF(32, 178, 616, 190) :
                new RectangleF(195, 95, 291, 291)).Contains(p)) return false;
            double value = Math.Clamp(blade ? (630 - p.X) / 3.75 : (363 - p.Y) / 2.45, 0, 100);
            if (!dragging || Math.Abs(value - level) > 11)
                SelectLevel(Step * (int)Math.Round(value / Step, MidpointRounding.AwayFromZero));
            return true;
        }

        void InvalidateMeter()
        {
            if (Skin >= 4) { Invalidate(new Rectangle(Width*3/5,Height*2/3,Width*2/5,Height/6)); return; }
            int y = Skin switch { 1 => 316, 2 => 184, _ => 144 };
            int half = Skin == 3 ? 143 : 37;
            Invalidate(Rectangle.Ceiling(new RectangleF((340-half)*Width/680f,
                (y-97)*Height/SceneHeight, 2*half*Width/680f, 34*Height/SceneHeight)));
        }

        internal void AuditClick(int index, int value)
        {
            double a = (value*2.7-135)*Math.PI/180;
            double x = index == 1 ? 340+114*Math.Sin(a) : index == 2 ? 340 : 630-value*3.75;
            double y = index == 1 ? 249-114*Math.Cos(a) : index == 2 ? 363-value*2.45 : 240;
            var click = new System.Windows.Forms.MouseEventArgs(System.Windows.Forms.MouseButtons.Left,1,
                index >= 4 ? Width/2 : (int)Math.Round(x*Width/680),
                index >= 4 ? (int)Math.Round((527-value*2.5-VerticalTop)*Height/VerticalHeight) : (int)Math.Round((y-80)*Height/SceneHeight),0);
            OnMouseDown(click);
            OnMouseUp(click);
        }

        void DrawTheme(Graphics g, Panel4 panel)
        {
            if (Skin >= 4) { DrawVertical(g,panel); return; }
            bool satin = panel.skin == 1, blade = panel.skin == 3;
            if (!movingArt || !satin)
                g.DrawImageUnscaled(panel.art.Frame(movingArt ? 0 : level,ClientSize),0,0);
            g.ScaleTransform(Width / 680f, Height / SceneHeight);
            g.TranslateTransform(0, -80);
            g.InterpolationMode = InterpolationMode.HighQualityBilinear;
            g.PixelOffsetMode = PixelOffsetMode.Half;

            g.SmoothingMode = SmoothingMode.AntiAlias;
            if (movingArt)
            {
                var state=g.Save();
                if (satin) DrawSatin(g,panel,seconds,lean);
                else DrawVesper(g,panel,blade);
                g.Restore(state);
            }
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            Color text = satin ? Color.FromArgb(103,44,70) : Color.FromArgb(243,240,241);
            Color accent = satin ? Color.FromArgb(181,73,112) : Color.FromArgb(255,192,208);
            using var pen = new Pen(accent, 2.4f) { StartCap = LineCap.Round, EndCap = LineCap.Round };
            void Meter(int x, int y)
            {
                for (int i = -7; i <= 7; i++)
                {
                    float a = Math.Clamp(transmitted * 8 - Math.Abs(i), 0, 1);
                    pen.Color = a > 0 ? accent : Color.FromArgb(90, text);
                    float h = 0.45f + a * (11 - Math.Abs(i)) * (i % 2 == 0 ? 1f : .68f);
                    g.DrawLine(pen, x+4*i, y-h, x+4*i, y+h);
                }
            }
            if (blade) { Meter(234,144); Meter(446,144); }
            else Meter(340, satin ? 316 : 184);
            using var center = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center };
            using var ink = new SolidBrush(text);
            using var title = new Font(satin ? "Palatino Linotype" : "Segoe UI", 16, GraphicsUnit.Pixel);
            using var digits = new Font(satin ? "Palatino Linotype" : "Segoe UI", 56,
                satin ? FontStyle.Regular : FontStyle.Bold, GraphicsUnit.Pixel);
            g.DrawString(Math.Round(displayed) + "%", digits, ink, new PointF(340, satin ? 246 : blade ? 140 : 230), center);
            g.DrawString(L(16), title, ink, new PointF(340, satin ? 293 : blade ? 104 : 276), center);
            if (!blade) return;
            for (int i = 0; i <= 5; i++)
            {
                ink.Color = level == Step*i ? accent : Color.FromArgb(177,173,179);
                g.DrawString((i*Step).ToString(), title, ink, new PointF(630-75*i,347), center);
            }
        }
    }
}
