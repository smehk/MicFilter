using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;

partial class Host
{
    sealed partial class Slider
    {
        // Keep the five independently moving layers at the current monitor resolution.
        Bitmap satinWing, satinHalo, satinDial, satinFill, satinBow;
        Size satinSize;

        internal void DisposeSatin()
        {
            satinWing?.Dispose();
            satinHalo?.Dispose();
            satinDial?.Dispose();
            satinFill?.Dispose();
            satinBow?.Dispose();
            satinWing = satinHalo = satinDial = satinFill = satinBow = null;
            satinSize = Size.Empty;
        }

        Bitmap SatinLayer(string name)
        {
            using var stream = typeof(Host).Assembly.GetManifestResourceStream($"themes/seraphine-motion-{name}.png");
            using var original = new Bitmap(stream);
            double scale = Math.Min(1, Width / 1360d);
            var layer = new Bitmap(Math.Max(1,(int)Math.Round(original.Width * scale)),
                Math.Max(1,(int)Math.Round(original.Height * scale)), PixelFormat.Format32bppPArgb);
            using var graphics = Graphics.FromImage(layer);
            graphics.InterpolationMode = InterpolationMode.HighQualityBicubic;
            graphics.PixelOffsetMode = PixelOffsetMode.Half;
            graphics.DrawImage(original, new Rectangle(Point.Empty, layer.Size));
            return layer;
        }

        void DrawSatin(Graphics g, Panel4 panel, double seconds, double lean)
        {
            if (satinSize != ClientSize)
            {
                DisposeSatin();
                satinWing = SatinLayer("wing");
                satinHalo = SatinLayer("halo");
                satinDial = SatinLayer("dial");
                satinFill = SatinLayer("fill");
                satinBow = SatinLayer("bow");
                satinSize = ClientSize;
            }

            var saved = g.Save();
            g.ResetTransform();
            g.DrawImageUnscaled(panel.art.Trim(panel.ClientSize), -Left, -Top);
            g.Restore(saved);
            saved = g.Save();
            g.InterpolationMode = InterpolationMode.Bilinear;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.SmoothingMode = SmoothingMode.AntiAlias;

            double cycle = seconds / 6.8 % 1;
            double phase = cycle * Math.Tau;
            float breath = (float)(.5 - .5 * Math.Cos(phase));
            // Pivot each wing about its shoulder, mirrored across the face.
            for (int side = 0; side < 2; side++)
            {
                var wing = g.Save();
                if (side == 1)
                {
                    g.TranslateTransform(680,0);
                    g.ScaleTransform(-1,1);
                }
                g.TranslateTransform(262,231);
                g.RotateTransform(3.4f * breath);
                float flex = (float)Math.Sin(phase) * .012f;
                g.ScaleTransform(1 + flex, 1 - flex);
                g.DrawImage(satinWing, -258,-147,320,310);
                g.Restore(wing);
            }

            var ring = g.Save();
            g.TranslateTransform(340, 111 - 3 * breath);
            g.RotateTransform((float)Math.Sin(phase)*1.2f);
            g.DrawImage(satinHalo,-76,-25,152,52);
            if (cycle < .48)
            {
                double arc = Math.PI * cycle / .48;
                SatinGlint(g, (float)(-59*Math.Cos(arc)), (float)(-10*Math.Sin(arc)), (float)Math.Sin(arc));
            }
            g.Restore(ring);

            g.DrawImage(satinDial,188,97,304,300);
            // Expose the colored lace continuously, following the interpolated hand.
            float sweep = (float)(displayed * 2.7);
            if (sweep > 0)
            {
                var lace = g.Save();
                using var sector = new GraphicsPath();
                sector.AddPie(200,109,280,280,135f,sweep);
                g.SetClip(sector,CombineMode.Intersect);
                g.DrawImage(satinFill,188,97,304,300);
                g.Restore(lace);
            }
            if (cycle > .05 && cycle < .37)
            {
                double progress = (cycle - .05) / .32;
                double arc = (progress - .5) * 2.38;
                float glow = (float)Math.Sin(progress * Math.PI);
                float x = (float)(340 + 100 * Math.Sin(arc));
                float y = (float)(249 - 100 * Math.Cos(arc));
                using var reflection = new Pen(Color.FromArgb((int)(204*glow),Color.White),2.8f);
                reflection.StartCap = reflection.EndCap = LineCap.Round;
                g.DrawArc(reflection,240,149,200,200,(float)(arc * 180 / Math.PI) - 99,18);
                SatinGlint(g, x, y, glow);
            }
            SatinGlint(g,329,172,breath*breath);

            double angle = (sweep-135) * Math.PI / 180;
            g.TranslateTransform(340+(float)(114.15*Math.Sin(angle)),249-(float)(114.15*Math.Cos(angle)));
            g.RotateTransform((float)(lean * 15));
            g.DrawImage(satinBow,-36,-31,72,62);
            g.Restore(saved);
        }

        static void SatinGlint(Graphics g, float x, float y, float amount)
        {
            if (amount < .01f) return;
            using var beam = new Pen(Color.FromArgb((int)(240 * amount),Color.White),1.3f);
            float r = amount * 6;
            g.DrawLine(beam,x-r,y,x+r,y);
            g.DrawLine(beam,x,y-r,x,y+r);
            g.FillEllipse(Brushes.White,x-r*.3f,y-r*.3f,r*.6f,r*.6f);
        }
    }
}
