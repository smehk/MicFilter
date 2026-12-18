using System;
using System.Windows.Forms;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Threading;
using System.Runtime.InteropServices;
using Microsoft.Win32;
partial class Host
{
    static string settings = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), Brand.Id, "niveau.txt");
    static string command = "\"" + Environment.ProcessPath + "\" --tray";
    const string key = @"Software\Microsoft\Windows\CurrentVersion\Run";
    static bool Auto(bool? on = null)
    {
        try
        {
            using var k = on == true ? Registry.CurrentUser.CreateSubKey(key) : Registry.CurrentUser.OpenSubKey(key, on == false);
            if (on == true) k.SetValue(Brand.Id, command);
            if (on == false && k.GetValue(Brand.Id) as string == command) k.DeleteValue(Brand.Id, false);
            bool enabled = k?.GetValue(Brand.Id) as string == command;
            if (on.HasValue && enabled == on.Value)
            {
                try { WritePreference(Path.ChangeExtension(settings, "startup"), enabled ? "1" : "0"); }
                catch (IOException) { status = "Réglage non enregistré"; }
            }
            return enabled;
        }
        catch { return false; }
    }
    static Color ivory = Color.FromArgb(245, 240, 230);
    static Icon Logo() => Icon.ExtractAssociatedIcon(Environment.ProcessPath) ?? (Icon)SystemIcons.Application.Clone();
    static void WritePreference(string path, string value)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        string temp = path + ".tmp";
        File.WriteAllText(temp, value);
        File.Move(temp, path, true);
    }
    static void Save()
    {
        try { WritePreference(settings, level.ToString()); }
        catch { status = "Enregistrement impossible"; }
    }
    partial class Panel4 : Form
    {
        [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int val, int size);

        Point drag; bool moving;
        Rectangle select = new(206, 114, 180, 42), close = new(348, 15, 36, 34);
        int hover;
        bool preferences, followPointer;
        float gazeX, gazeY, blink;
        void SceneTick(Slider slider)
        {
            double now = System.Diagnostics.Stopwatch.GetTimestamp() / (double)System.Diagnostics.Stopwatch.Frequency;
            bool active = skin != 0 && !preferences && followPointer && PanelVisible;
            slider.AnimateScene(active ? now : -1);
            double phase=now%11.5;
            float next=active ? (float)Math.Max(0,1-Math.Min(Math.Abs(phase-3.8),Math.Abs(phase-9.8))/.105) : 0;
            if (next != blink) { blink = next; Invalidate(R(22,22,95,38)); }
        }
        readonly VoiceTest voice = new(previewing);
        readonly Popup languages = new();
        readonly System.Windows.Forms.Timer feedback = new() { Interval=33 };
        bool startup;
        void SyncFeedback()
        {
            bool run=PanelVisible && !previewing && updatePercent < 0;
            LevelMeter.Enable(run && !preferences);
            ((Slider)Controls[0]).ResetMeter();
            SceneTick((Slider)Controls[0]);
            feedback.Enabled=run && (!preferences || followPointer);
        }
        static (float X,float Y) Direction(Point p)
        {
            float dx=p.X-38, dy=p.Y-27;
            // Reach both sides even with the window against the edge of the screen.
            float x=dx/(Math.Abs(dx)+(dx<0?10f:55f));
            float y=dy/(Math.Abs(dy)+(dy<0?10f:70f));
            return (MathF.Round(x*16)/16,MathF.Round(y*16)/16);
        }
        internal int previous = level > 0 ? level : 100;
        Rectangle R(int x,int y,int w,int h) => new(Px(x),Px(y),Px(w),Px(h));
        Rectangle gear = new(276,15,36,34), minimize = new(312,15,36,34), raw = new(206,172,180,42), locale = new(196,79,188,37), boot = new(326,124,58,34);
        float ScaleFactor => previewing ? 1f : DeviceDpi / 96f;
        int Px(int value) => (int)Math.Round(value * ScaleFactor);
        Point Physical(int x, int y) => new(Px(x), Px(y));
        Point Logical(Point point) => new((int)(point.X / ScaleFactor), (int)(point.Y / ScaleFactor));
        void Fit()
        {
            bool wide = skin != 0 && !preferences;
            int extra = skin >= 4 ? 148 : 0;
            Size = wide ? new Size(Px(510),Px(378+extra)) : new Size(Px(410),Px(preferences ? 358 : 275));
            gear.X = wide ? 376 : 276;
            minimize.X = wide ? 412 : 312;
            close.X = wide ? 448 : 348;
            select = wide ? new(40,306+extra,278,42) : new(206,114,180,42);
            raw = wide ? new(332,306+extra,138,42) : new(206,172,180,42);
            BackColor = wide ? art.Background : Graphite;
            Controls[0].BackColor = BackColor;
            voice.Bounds = R(24,244+slide,360,102);
            Controls[0].Bounds = wide ? R(0,60,510,238+extra) : R(14,74+slide,180,168);
            Invalidate(true);
        }
        protected override void OnDpiChanged(DpiChangedEventArgs e)
        {
            base.OnDpiChanged(e);
            Fit();
            FinishTransition();
            if (list.Visible) list.Close();
            KeepVisible();
        }

        public void SyncPicker()
        {
            if (list.Visible) Scan();
            if ((level == 0) != (rawTarget == 1f)) StartTransition(false);
        }
        public void Warm() => Scan();
        public Panel4()
        {
            transition.Tick += (_,_) => AdvanceTransition();
            Disposed += (_,_) => transition.Dispose();
            list.Closed += (_, e) => Dismissed(e.CloseReason, PointToClient(Control.MousePosition), GetMessageTime());
            Text = Brand.Name; AutoScaleMode = AutoScaleMode.None; BackColor = Graphite; ForeColor = ivory; TopMost = true;
            MinimizeBox = true; MaximizeBox = false;
            FormBorderStyle = FormBorderStyle.None; Size = new Size(410, 275); ShowInTaskbar = true; DoubleBuffered = true; StartPosition = FormStartPosition.Manual;
            var slider = new Slider { Bounds = new Rectangle(14,74,180,168), AccessibleName = L(16) };
            Controls.Add(slider);
            voice.Visible = false;
            Controls.Add(voice);
            if (!previewing) ApplySkin(ReadSkin());
            Disposed += (_,_) => { art?.Dispose(); languages.Dispose(); list.Dispose(); };
            feedback.Tick += (_,_) =>
            {
                if (!PanelVisible) return;
                if (!preferences) slider.ReadMeter();
                if (skin != 0 && !preferences && followPointer) SceneTick(slider);
                if (followPointer) Gaze(PointToClient(Cursor.Position));
            };
            Disposed += (_,_) => { feedback.Dispose(); LevelMeter.Enable(false); };
            VisibleChanged += (_,_) => SyncWindow();
            Resize += (_,_) => SyncWindow();
            FormClosing += (_, e) => { if (!quit && e.CloseReason == CloseReason.UserClosing) { e.Cancel = true; Conceal(); } };
        }
        protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); int c = 2; DwmSetWindowAttribute(Handle, 33, ref c, 4); }


        public void Preferences(bool open)
        {
            if (updatePercent >= 0 && open) return;
            if (list.Visible) list.Close();
            languages.Close();
            bool changed = preferences != open;
            preferences = open;
            if (open) { startup = previewing || Auto(); autoUpdate = previewing || Updates.Enabled; }
            Fit();
            if (Visible) KeepVisible();
            Controls[0].Visible = !open && updatePercent < 0;
            voice.Visible = open;
            SyncFeedback();
            if (open) voice.Focus(); else Controls[0].Focus();
            hover = 0;
            if (changed) StartTransition(true);
            Invalidate(true);
        }
        void ToggleRaw()
        {
            if (level > 0) { previous = level; level = 0; }
            else level = previous;
            ((Slider)Controls[0]).AnimateToLevel();
            StartTransition(false);
            Save(); Invalidate(true); RefreshUi?.Invoke();
        }
        void Languages()
        {
            if (languages.Visible) { languages.Close(); return; }
            while (languages.Items.Count != 0) languages.Items[0].Dispose();
            foreach (var pair in Labels)
            {
                string code = pair.Key;
                var row = languages.AddRow(pair.Value[0], 5, (_,_) =>
                {
                    try
                    {
                        using var k = Registry.CurrentUser.CreateSubKey(LocaleKey);
                        k.SetValue("Language",code);
                    }
                    catch (Exception) { System.Media.SystemSounds.Exclamation.Play(); }
                    Translate(code);
                });
                row.Tag = code;
                row.Checked = language == code;
            }
            languages.Show(this, Physical(196,117));
        }
        void Translate(string code)
        {
            language = code;
            ready = false; lastScan = -1;
            Controls[0].AccessibleName = L(16);
            voice.Translate(); Invalidate(true);
            RefreshUi?.Invoke();
        }
        int Hit(Point point)
        {
            var p = Logical(point);
            if (close.Contains(p)) return 3;
            if (minimize.Contains(p)) return 7;
            if (updatePercent >= 0) return 0;
            if (gear.Contains(p)) return 2;
            p.Y -= slide;
            if (preferences) return appearance.Contains(p) ? 8 : updates.Contains(p) ? 9 : locale.Contains(p) ? 5 : boot.Contains(p) ? 6 : 0;
            return select.Contains(p) ? 1 : raw.Contains(p) ? 4 : 0;
        }
        void Gaze(Point point)
        {
            if (!followPointer) return;
            var pos = Logical(point);
            if (!preferences && skin != 0) pos.Offset(skin is 1 or 5 ? -43 : -19,-14);
            var (a,b) = Direction(pos);
            if (a == gazeX && b == gazeY) return;
            static float Approach(float from, float to) => Math.Abs(to-from) < .02f ? to : from + (to-from)*.45f;
            gazeX = Approach(gazeX,a);
            gazeY = Approach(gazeY,b); Invalidate(R(20,10,100,62));
        }
        protected override void OnMouseMove(MouseEventArgs e)
        {
            if (moving) { var p = Cursor.Position; Location = new Point(p.X - drag.X, p.Y - drag.Y); return; }
            int n = Hit(e.Location);
            if (n != hover) { hover = n; Cursor = n == 0 ? Cursors.Default : Cursors.Hand; Invalidate(); }
        }
        protected override void OnMouseLeave(EventArgs e) { hover = 0; Invalidate(); }
        int pressed;
        protected override void OnMouseDown(MouseEventArgs e)
        {
            if (e.Button != MouseButtons.Left) return;
            pressed = Hit(e.Location);
            if (pressed == 1) PickerDown(GetMessageTime());
            if (pressed == 0 && e.Y < Px(60)) { moving = true; drag = e.Location; Capture = true; }
        }
        protected override void OnMouseUp(MouseEventArgs e)
        {
            if (moving) { moving = false; Capture = false; Remember(); return; }
            if (e.Button != MouseButtons.Left || pressed != Hit(e.Location)) return;
            switch (pressed)
            {
                case 1: if (!skipPicker && dismissal == null) Pick(); skipPicker = false; dismissal = null; break;
                case 2: Preferences(!preferences); break;
                case 3: Conceal(); break;
                case 7: WindowState = FormWindowState.Minimized; break;
                case 4: ToggleRaw(); break;
                case 5: Languages(); break;
                case 8: ChooseSkin(); break;
                case 9:
                    if (!previewing) { Updates.Enabled = !autoUpdate; autoUpdate = Updates.Enabled; }
                    Invalidate();
                    break;
                case 6: startup = Auto(!startup); StartTransition(false); Invalidate(); break;
            }
        }
        static readonly string[] GearRows =
        {
            ".......####.......",
            ".......####.......",
            "...##..####..##...",
            "..##############..",
            "..##############..",
            "...############...",
            "...####....####...",
            "######......######",
            "######......######",
            "######......######",
            "######......######",
            "...####....####...",
            "...############...",
            "..##############..",
            "..##############..",
            "...##..####..##...",
            ".......####.......",
            ".......####.......",
        };
        void DrawGear(Graphics g)
        {
            var state = g.Save();
            g.SmoothingMode = SmoothingMode.None;
            using var ink = new SolidBrush(ivory);
            for (int y=0; y<GearRows.Length; y++)
            {
                var row = GearRows[y];
                for (int x=0; x<row.Length;)
                {
                    if (row[x] != '#') { x++; continue; }
                    int start = x++;
                    while (x<row.Length && row[x]=='#') x++;
                    g.FillRectangle(ink,Rectangle.FromLTRB(Px(gear.X+9+start),Px(23+y),Px(gear.X+9+x),Px(24+y)));
                }
            }
            g.Restore(state);
        }
        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            using var pen = new Pen(ivory,1.5f*ScaleFactor) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round };
            var fill = Color.FromArgb(49,50,52);
            var hot = Color.FromArgb(62,63,65);
            void Box(Rectangle r,Color color,int radius=9)
            {
                using var b = new SolidBrush(color);
                g.FillRoundedRectangle(b,R(r.X,r.Y,r.Width,r.Height),new Size(Px(radius),Px(radius)));
            }
            void Label(string text,Rectangle rect,int size,Color color,bool center=false,bool bold=false,bool geometric=false)
                => OrbitText(g,text,rect,size*ScaleFactor,color,center,bold,geometric);

            if (updatePercent >= 0) { PaintUpdate(g); return; }
            if (!preferences && skin != 0) { PaintTheme(g); return; }
            Pixel.Logo(g,R(24,15,28,35),gazeX,gazeY);
            Label(preferences?L(2):Brand.Name,R(62,14,preferences?210:111,37),20,ivory,false,true,true);
            if (hover==7) Box(minimize,hot);
            g.DrawLine(pen,Physical(325,33),Physical(335,33));
            if (hover==3) Box(close,hot);
            if (hover==2) Box(gear,hot);
            g.DrawLine(pen,Physical(361,27),Physical(371,37));g.DrawLine(pen,Physical(371,27),Physical(361,37));
            int y = slide;
            if (preferences)
            {
                g.DrawLines(pen,new[]{Physical(293,27),Physical(287,33),Physical(293,39)});
                g.DrawLine(pen,Physical(288,33),Physical(302,33));
                using var divider = new Pen(hot);
                g.DrawLine(divider,Physical(24,64),Physical(384,64));
                PaintChoices(g,y);
                Label(L(1),R(24,79+y,165,37),15,ivory,false,false,true);
                Box(locale with { Y = locale.Y+y },hover==5?hot:fill);
                Pixel.Flag(g,R(207,90+y,24,16),language);
                Label(L(0),R(241,79+y,118,37),14,ivory);
                g.DrawLines(pen,new[]{Physical(362,95+y),Physical(367,100+y),Physical(372,95+y)});
                Label(L(4),R(24,124+y,298,34),15,ivory,false,false,true);
                using var sw = new SolidBrush(Blend(Color.DimGray,ivory,switchAmount));
                using var knob = new SolidBrush(Blend(ivory,Graphite,switchAmount));
                g.FillRoundedRectangle(sw,R(346,132+y,38,20),new Size(Px(20),Px(20)));
                g.FillEllipse(knob,R(349+(int)Math.Round(18*switchAmount),135+y,14,14));
                return;
            }
            var muted = Color.FromArgb(204,203,199);
            string label = StateLabel();
            using var small = new Font("Segoe UI",12*ScaleFactor,GraphicsUnit.Pixel);
            int length = Math.Min(Px(84),TextRenderer.MeasureText(g,label,small,Size.Empty,TextFormatFlags.NoPadding).Width+2);
            using var dot = new SolidBrush(status=="Actif"?ivory:Color.Wheat);
            g.FillEllipse(dot,new Rectangle(Px(257)-length,Px(30),Px(6),Px(6)));
            TextRenderer.DrawText(g,label,small,new Rectangle(Px(270)-length,Px(16),length,Px(33)),muted,TextFormatFlags.SingleLine|TextFormatFlags.VerticalCenter|TextFormatFlags.NoPadding|TextFormatFlags.EndEllipsis);
            DrawGear(g);
            Label(L(16),R(207,71+y,186,34),15,muted,false,false,true);
            Box(select with { Y = select.Y+y },hover==1?hot:fill,11);
            pen.Color=muted;
            var iconState = g.Save();
            g.TranslateTransform(Px(select.X), Px(select.Y+1+y));
            g.ScaleTransform(ScaleFactor, ScaleFactor);
            DrawMicrophone(g, ivory);
            g.Restore(iconState);
            string input = mic=="Sélectionner un micro" ? L(35) : mic;
            if (input.StartsWith("Microphone (",StringComparison.OrdinalIgnoreCase) && input.EndsWith(')')) input=input[12..^1];
            Label(input,R(239,114+y,117,42),14,ivory);
            g.DrawLines(pen,new[]{Physical(363,133+y),Physical(368,138+y),Physical(373,133+y)});
            Box(raw with { Y = raw.Y+y },Blend(hover==4?hot:BackColor,ivory,rawAmount),42);
            pen.Color=Blend(Color.FromArgb(85,85,85),ivory,rawAmount);
            g.DrawRoundedRectangle(pen,R(206,172+y,180,42),new Size(Px(42),Px(42)));
            Label(L(14),R(206,172+y,180,42),14,Blend(ivory,Graphite,rawAmount),true,false,true);
        }
    }
}
