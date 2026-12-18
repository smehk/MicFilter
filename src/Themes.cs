using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using Microsoft.Win32;

partial class Host
{
    static readonly string[] ThemeIds = { "orbit", "seraphine", "vesper-rose", "vesper-lame", "vesper-dechue", "seraphine-lame" };
    static readonly string[] ThemeNames = { "Orbit", "Séraphine Satin", "Vesper Rosé", "Vesper Lame", "Vesper Déchue", "Séraphine Lame" };

    internal sealed partial class ThemeArt : IDisposable
    {
        readonly Bitmap[] frames = new Bitmap[6];
        internal bool RebuildFrames;
        Size dimensions;
        Bitmap trim;
        readonly string id;
        readonly Bitmap lace;
        public readonly Bitmap Mark;
        public readonly Color Background;
        public ThemeArt(int index)
        {
            id = ThemeIds[index];
            Background = index is 1 or 5 ? Color.FromArgb(255,243,247) : Color.FromArgb(21,21,24);
            var baseId = index switch { 4 => "vesper-lame", 5 => "seraphine", _ => id };
            lace = Load("lace",baseId);
            Mark = Load("mark",baseId);
        }
        Bitmap Load(string suffix,string resource = null)
        {
            using var stream = typeof(Host).Assembly.GetManifestResourceStream($"themes/{resource ?? id}-{suffix}.png");
            using var source = new Bitmap(stream);
            return source.Clone(new Rectangle(0,0,source.Width,source.Height),System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
        }
        public Bitmap Trim(Size size)
        {
            if (trim?.Size == size) return trim;
            trim?.Dispose();
            trim = Surface(size);
            using var g = Graphics.FromImage(trim);
            g.Clear(Background);
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            if (id is "seraphine" or "seraphine-lame")
            {
                // The four SVG corners were exported with unequal transparent margins.
                // Mirror the same motif at the physical edges, including fractional DPI.
                g.PixelOffsetMode = PixelOffsetMode.Half;
                int w=(int)Math.Round(size.Width*300d/1360);
                int h=w;
                foreach(int x in new[]{0,size.Width})
                foreach(int y in new[]{0,size.Height})
                {
                    var state=g.Save();
                    g.TranslateTransform(x,y);
                    g.ScaleTransform(x==0 ? 1 : -1,y==0 ? 1 : -1);
                    g.DrawImage(lace,new Rectangle(0,0,w,h),11,11,300,300,GraphicsUnit.Pixel);
                    g.Restore(state);
                }
            }
            else g.DrawImage(lace,new Rectangle(Point.Empty,size));
            return trim;
        }
        static Bitmap Surface(Size size) => new Bitmap(size.Width,size.Height,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);

        // Keep just the active theme at the monitor's physical pixel density.
        public Bitmap Frame(int percent, Size size)
        {
            if (dimensions != size)
            {
                foreach (var old in frames) old?.Dispose();
                Array.Clear(frames);
                dimensions = size;
            }
            if (id is "vesper-dechue" or "seraphine-lame") return VerticalFrame(percent,size);
            int index = percent/20;
            if (frames[index] != null) return frames[index];
            // Lossless 96 DPI renders avoid scaling the full 2x artwork on first click.
            // At any other size render directly from the high-resolution originals.
            if (size == new Size(510,238) && !RebuildFrames)
                return frames[index] = Load(percent+"-96");
            using var source = Load(percent.ToString());
            var next = Surface(size);
            using var g = Graphics.FromImage(next);
            g.Clear(Background);
            g.ScaleTransform(size.Width/680f,size.Height/(238f/.75f));
            g.TranslateTransform(0,-80);
            g.InterpolationMode = InterpolationMode.HighQualityBilinear;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            var scene = new Rectangle(0,0,680,504);
            if (id=="seraphine")
            {
                var state=g.Save();
                g.ResetTransform();
                int top=(int)Math.Round(60*size.Width/510d);
                g.DrawImageUnscaled(Trim(new Size(size.Width,(int)Math.Round(378*size.Width/510d))),0,-top);
                g.Restore(state);
            }
            else g.DrawImage(lace,scene);
            g.DrawImage(source,scene);
            return frames[index] = next;
        }
        public void Dispose()
        {
            foreach (var old in frames) old?.Dispose();
            trim?.Dispose();
            wings?.Dispose();
            lace.Dispose();
            Mark.Dispose();
        }
    }

    partial class Panel4
    {
        internal int skin;
        internal ThemeArt art;
        bool autoUpdate;
        readonly Rectangle appearance = new(196,163,188,37), updates = new(326,206,58,34);
        static int ReadSkin()
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(LocaleKey);
                return Math.Max(0,Array.FindIndex(ThemeIds,id => string.Equals(id,key?.GetValue("Skin") as string,StringComparison.OrdinalIgnoreCase)));
            }
            catch { return 0; }
        }
        void ApplySkin(int index)
        {
            if (index == skin) return;
            var next = index == 0 ? null : new ThemeArt(index);
            ((Slider)Controls[0]).ClearDecor();
            art?.Dispose();
            art = next;
            skin = index;
            Fit();
            Invalidate(true);
        }
        void ChooseSkin()
        {
            if (languages.Visible) { languages.Close(); return; }
            while (languages.Items.Count > 0) languages.Items[0].Dispose();
            for (int i=0; i<ThemeIds.Length; i++)
            {
                int index = i;
                var row = languages.AddRow(ThemeNames[i],6,(_,_) =>
                {
                    if (!previewing)
                    {
                        try
                        {
                            using var key = Registry.CurrentUser.CreateSubKey(LocaleKey);
                            key.SetValue("Skin",ThemeIds[index]);
                        }
                        catch { System.Media.SystemSounds.Exclamation.Play(); return; }
                    }
                    ApplySkin(index);
                    Preferences(false);
                });
                row.Checked = i == skin;
            }
            languages.Show(this,Physical(384,201),ToolStripDropDownDirection.BelowLeft);
        }
        void PaintChoices(Graphics g,int y)
        {
            var (theme,update) = language switch
            {
                "fr" => ("Apparence","Mises à jour automatiques"),
                "de" => ("Design","Automatische Updates"),
                "es" => ("Apariencia","Actualizaciones automáticas"),
                "it" => ("Aspetto","Aggiornamenti automatici"),
                "pt" => ("Aparência","Atualizações automáticas"),
                "tr" => ("Görünüm","Otomatik güncellemeler"),
                _ => ("Appearance","Automatic updates")
            };
            OrbitText(g,theme,R(24,163+y,165,37),15*ScaleFactor,ivory,false,false,true);
            using var bg = new SolidBrush(hover==8 ? Color.FromArgb(62,63,65) : Color.FromArgb(49,50,52));
            g.FillRoundedRectangle(bg,R(196,163+y,188,37),new Size(Px(9),Px(9)));
            OrbitText(g,ThemeNames[skin],R(208,163+y,146,37),14*ScaleFactor,ivory);
            using var pen = new Pen(ivory,1.5f*ScaleFactor);
            g.DrawLines(pen,new[]{Physical(362,179+y),Physical(367,184+y),Physical(372,179+y)});
            OrbitText(g,update,R(24,206+y,298,34),15*ScaleFactor,ivory,false,false,true);
            bg.Color = autoUpdate ? ivory : Color.DimGray;
            g.FillRoundedRectangle(bg,R(346,214+y,38,20),new Size(Px(20),Px(20)));
            bg.Color = autoUpdate ? Graphite : ivory;
            g.FillEllipse(bg,R(autoUpdate?367:349,217+y,14,14));
        }
        void PaintTheme(Graphics g)
        {
            bool pink = skin is 1 or 5;
            Color ink = pink ? Color.FromArgb(104,46,73) : ivory;
            Color line = pink ? Color.FromArgb(215,157,180) : Color.FromArgb(80,76,82);
            Color fill = pink ? Color.FromArgb(255,250,252) : Color.FromArgb(31,30,34);
            int left = pink ? 112 : 82;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.DrawImageUnscaled(art.Trim(ClientSize),0,0);
            int mx = pink ? 51 : 27;
            g.DrawImage(art.Mark,R(mx,25,60,38));
            using var brush = new SolidBrush(pink ? ink : Color.FromArgb(75,3,18));
            float eyeX = (mx+29.7f)*ScaleFactor, eyeY=41*ScaleFactor;
            float lid = (1-blink*.94f)*ScaleFactor;
            brush.Color = pink ? ink : Color.FromArgb(15,13,18);
            g.FillEllipse(brush,eyeX-7.5f*ScaleFactor,eyeY-5.3f*ScaleFactor,15*ScaleFactor,10.6f*ScaleFactor);
            brush.Color=Color.FromArgb(255,248,245);
            g.FillEllipse(brush,eyeX-6.7f*ScaleFactor,eyeY-4.6f*lid,13.4f*ScaleFactor,9.2f*lid);
            brush.Color = pink ? ink : Color.FromArgb(101,4,22);
            eyeX+=gazeX*2.8f*ScaleFactor;
            eyeY+=gazeY*lid;
            g.FillEllipse(brush,eyeX-3.5f*ScaleFactor,eyeY-3.5f*lid,7*ScaleFactor,7*lid);
            g.FillEllipse(Brushes.White,eyeX+.25f*ScaleFactor,eyeY-2*lid,1.65f*ScaleFactor,1.65f*lid);
            using var font = new Font("Georgia",22*ScaleFactor,FontStyle.Bold,GraphicsUnit.Pixel);
            TextRenderer.DrawText(g,Brand.Name,font,R(left,27,127,36),ink,TextFormatFlags.NoPadding|TextFormatFlags.VerticalCenter|TextFormatFlags.SingleLine);
            OrbitText(g,StateLabel(),R(left+128,28,370-left-128,32),11*ScaleFactor,ink);
            using var p = new Pen(ink,1.45f*ScaleFactor) {StartCap=LineCap.Round,EndCap=LineCap.Round};
            foreach (var (rect,id) in new[]{(gear,2),(minimize,7),(close,3)})
                if (hover == id) { brush.Color=Color.FromArgb(28,ink); g.FillEllipse(brush,R(rect.X,rect.Y,34,34)); }
            var state = g.Save();
            g.TranslateTransform(Px(394),Px(32));
            g.DrawEllipse(p,-Px(7),-Px(7),Px(14),Px(14));
            g.DrawEllipse(p,-Px(3),-Px(3),Px(6),Px(6));
            for(int i=0;i<8;i++){g.DrawLine(p,0,Px(7),0,Px(9));g.RotateTransform(45);}
            g.Restore(state);
            g.DrawLine(p,Physical(425,33),Physical(435,33));
            g.DrawLine(p,Physical(461,27),Physical(471,37));
            g.DrawLine(p,Physical(471,27),Physical(461,37));
            int y=select.Y+slide;
            foreach (var (rect,id) in new[]{(select,1),(raw,4)})
            {
                bool on = id==4 && level==0;
                var box = R(rect.X,y,rect.Width,rect.Height);
                var radius = new Size(Px(pink?18:8),Px(pink?18:8));
                brush.Color = on ? ink : fill;
                p.Color = hover==id ? ink : line;
                g.FillRoundedRectangle(brush,box,radius);
                g.DrawRoundedRectangle(p,box,radius);
            }
            state=g.Save();
            g.TranslateTransform(Px(45),Px(y+1));
            g.ScaleTransform(ScaleFactor,ScaleFactor);
            DrawMicrophone(g,ink);
            g.Restore(state);
            OrbitText(g,mic=="Sélectionner un micro"?L(35):mic,R(84,y,197,42),14*ScaleFactor,ink);
            p.Color=ink;
            g.DrawLines(p,new[]{Physical(291,y+19),Physical(296,y+24),Physical(301,y+19)});
            OrbitText(g,L(14),R(335,y,132,42),13*ScaleFactor,level==0?fill:ink,true,true);
        }
    }
}
