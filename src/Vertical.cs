using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;

partial class Host
{
    // Portrait artwork uses its own 650-wide design grid. The native header
    // and device picker retain their original size at every DPI.
    const float VerticalTop = 60 * 650f / 510;
    const float VerticalHeight = 386 * 650f / 510;

    internal sealed partial class ThemeArt
    {
        Bitmap wings;
        Bitmap VerticalLayer(string suffix, Size size)
        {
            using var source = Load(suffix);
            var result = Surface(size);
            using var canvas = Graphics.FromImage(result);
            canvas.InterpolationMode = InterpolationMode.HighQualityBilinear;
            canvas.PixelOffsetMode = PixelOffsetMode.Half;
            canvas.DrawImage(source,new Rectangle(0,-(int)Math.Round(size.Width*60d/510),
                size.Width,(int)Math.Round(size.Width*526d/510)));
            return result;
        }
        Bitmap VerticalFrame(int percent, Size size)
        {
            if (wings?.Size != size)
            {
                wings?.Dispose();
                wings = VerticalLayer("wings",size);
            }
            return frames[percent/20] ??= VerticalLayer(percent.ToString(),size);
        }
        public void Portrait(Graphics g, Size size, double value, double time, double lean)
        {
            int stop = 20*(int)Math.Floor(value/20);
            var knife = Frame(stop,size);
            g.DrawImageUnscaled(Trim(new Size(size.Width,(int)Math.Round(size.Width*526d/510))),0,
                -(int)Math.Round(size.Width*60d/510));
            int lift = (int)Math.Round(size.Height*(Math.Sin(time*1.8)*.007 + lean*.012));
            if (lift == 0) g.DrawImageUnscaled(wings,0,0);
            else
            {
                g.InterpolationMode = InterpolationMode.Bilinear;
                g.DrawImage(wings,0,-lift,size.Width,size.Height+lift*2);
            }
            g.DrawImageUnscaled(knife,0,0);
            if (value <= stop || stop >= 100) return;
            // Blend neighbouring deposits, preserving the gaps in the liquid film.
            using var alpha = new ImageAttributes();
            alpha.SetColorMatrix(new ColorMatrix { Matrix33=(float)(value-stop)/20 });
            var bounds = new Rectangle(size.Width*2/5,size.Height*2/5,size.Width/5,size.Height*3/5);
            g.DrawImage(Frame(stop+20,size),bounds,bounds.X,bounds.Y,bounds.Width,bounds.Height,GraphicsUnit.Pixel,alpha);
        }
    }

    sealed partial class Slider
    {
        bool VerticalLevel(Point point)
        {
            if (!dragging && (point.X < Width/4 || point.X > 3*Width/4)) return false;
            var y = VerticalTop + point.Y*VerticalHeight/Math.Max(1,Height);
            double value = Math.Clamp(((Skin == 5 ? 527 : 525)-y)/2.5,0,100);
            if (!dragging || Math.Abs(value-level)>11)
                SelectLevel(Step*(int)Math.Round(value/Step,MidpointRounding.AwayFromZero));
            return true;
        }

        void DrawVertical(Graphics g,Panel4 panel)
        {
            bool pink = Skin == 5;
            double time = movingArt ? seconds : 0;
            panel.art.Portrait(g,ClientSize,displayed,time,lean);
            g.ScaleTransform(Width/650f,Height/VerticalHeight);
            g.TranslateTransform(0,-VerticalTop);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            var text = pink ? Color.FromArgb(103,44,70) : Color.FromArgb(242,235,239);
            var accent = pink ? Color.FromArgb(177,65,105) : Color.FromArgb(255,188,205);
            float front = (pink?527:525)-(float)displayed*2.5f;
            using var ink = new SolidBrush(text);
            using var pen = new Pen(accent,2) { StartCap=LineCap.Round, EndCap=LineCap.Round };
            g.DrawLine(pen,366,front,379,front);
            ink.Color=accent;
            PointF[] marker = [new(379,front-6),new(385,front),new(379,front+6),new(373,front)];
            g.FillPolygon(ink,marker);
            g.DrawPolygon(Pens.White,marker);
            if (movingArt && displayed > 0)
            {
                // Small rivulets advance down both bevels and fade before the tip.
                for(int j=0;j<8;j++)
                {
                    double t = (time*(.18+j*.016)+j*.618)%1;
                    float y = front+(float)(t*t)*(524-front);
                    float x = 325+(j%2==0?-1:1)*(6+j*2)*Math.Clamp((523-y)/55,0,1);
                    float a = (float)Math.Sin(t*Math.PI)*Math.Clamp((524-front)/80,0,1);
                    ink.Color=Color.FromArgb((int)(a*204),119,0,19);
                    g.FillEllipse(ink,x-1.7f,y-5,3.4f,7);
                    ink.Color=Color.FromArgb((int)(a*180),255,225,222);
                    g.FillEllipse(ink,x-.9f,y-1,1.1f,2);
                }
            }
            for(int i=-13;i<=13;i++)
            {
                float a=Math.Clamp(transmitted*14-Math.Abs(i),0,1);
                float h=1+a*(20-Math.Abs(i))*(i%3==0?1f:.6f);
                pen.Color=a>0?accent:Color.FromArgb(130,text);
                g.DrawLine(pen,487+i*5,434-h,487+i*5,434+h);
            }
            using var center = new StringFormat { Alignment=StringAlignment.Center, LineAlignment=StringAlignment.Center };
            using var digits = new Font("Georgia",62,GraphicsUnit.Pixel);
            using var percent = new Font("Georgia",32,GraphicsUnit.Pixel);
            using var caption = new Font("Segoe UI",15,GraphicsUnit.Pixel);
            ink.Color=text;
            g.DrawString(Math.Round(displayed).ToString(),digits,ink,new PointF(146,432),center);
            g.DrawString("%",percent,ink,new PointF(displayed>=99.5?219:199,432),center);
            g.DrawString(L(16),caption,ink,new PointF(163,490),center);
            var output = language switch {
                "fr"=>"Niveau de sortie", "es"=>"Nivel de salida", "de"=>"Ausgangspegel",
                "it"=>"Livello di uscita", "pt"=>"Nível de saída", "tr"=>"Çıkış seviyesi", _=>"Output level"
            };
            g.DrawString(output,caption,ink,new PointF(487,490),center);
        }
    }
}
