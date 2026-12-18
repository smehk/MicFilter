using System;
using System.Drawing;
using System.Windows.Forms;
using System.IO;
partial class Host
{
    partial class Panel4
    {
        static readonly string[] PreviewIds = ThemeIds;
        void FitPreview(int index)
        {
            ApplySkin(index);
            Fit();
            var expected = index == 0 ? new Size(410,275) : new Size(510,index >= 4 ? 526 : 378);
            if (ClientSize != expected || !ClientRectangle.Contains(Controls[0].Bounds))
                throw new InvalidOperationException($"Skin layout {PreviewIds[index]} {ClientSize} {Controls[0].Bounds}");
        }
        void DrawPreview(Bitmap bmp)
        {
            DrawToBitmap(bmp, ClientRectangle);
            // A hidden parent skips child controls during WM_PRINT.
            Controls[0].DrawToBitmap(bmp, Controls[0].Bounds);
        }
        public void RenderSkin()
        {
            _ = Handle;
            level = 80;
            for (int index = 0; index < PreviewIds.Length; index++)
            {
                FitPreview(index);
                ((Slider)Controls[0]).AnimateToLevel();
                using var bmp = new Bitmap(Width, Height, System.Drawing.Imaging.PixelFormat.Format24bppRgb);
                foreach (string code in Labels.Keys)
                {
                    Translate(code);
                    mic = L(29) + " (USB)";
                    DrawPreview(bmp);
                    var name = index == 0 ? (code == "fr" ? "default" : code)
                        : PreviewIds[index] + (code == "fr" ? "" : "-" + code);
                    using var stream = File.Create($"skin-{name}.bmp");
                    bmp.Save(stream, System.Drawing.Imaging.ImageFormat.Bmp);
                }
            }
        }
        // Deterministic full-window animation samples, no device or preferences.
        public void RenderMotion()
        {
            _ = Handle;
            mic = "Microphone (USB)";
            status = "Actif";
            Translate("fr");
            var slider = (Slider)Controls[0];
            int[] levels = {20,80,40,100,0,60};
            using var log = new StreamWriter("timing.txt");
            for(int i=1;i<PreviewIds.Length;i++)
            {
                FitPreview(i);
                using var bmp = new Bitmap(Width,Height);
                double elapsed=0;
                for(int n=0;n<180;n++)
                {
                    int segment = n/36;
                    slider.SampleMotion(levels[segment],levels[segment+1],(n%36)*1000d/30, n/30d);
                    var tick = System.Diagnostics.Stopwatch.GetTimestamp();
                    DrawPreview(bmp);
                    if(n>0) elapsed+=System.Diagnostics.Stopwatch.GetElapsedTime(tick).TotalMilliseconds;
                    bmp.Save($"motion-{i}-{n:D3}.png");
                }
                log.WriteLine($"{ThemeIds[i]} mean render {elapsed/179:F2} ms");
            }
        }

        public void BenchUi(bool regenerate)
        {
            using var log = new StreamWriter("bench-ui.txt");
            _ = Handle;
            var dial = (Slider)Controls[0];
            for (int index=0; index<PreviewIds.Length; index++)
            {
                var timer = System.Diagnostics.Stopwatch.StartNew();
                FitPreview(index);
                if (index>0) art.RebuildFrames = regenerate;
                using var bmp = new Bitmap(dial.Width,dial.Height);
                void Paint(int n)
                {
                    level = n*20;
                    dial.Settle();
                    dial.DrawToBitmap(bmp,dial.ClientRectangle);
                }
                Paint(4);
                double first = timer.Elapsed.TotalMilliseconds;
                for (int n=0; n<6; n++)
                {
                    Paint(n);
                    bmp.Save($"check-{index}-{n}.png");
                    if(index is >0 and <4 && regenerate) art.Frame(n*20,dial.Size).Save($"{ThemeIds[index]}-{n*20}-96.png",System.Drawing.Imaging.ImageFormat.Png);
                }
                double[] times = new double[60];
                for(int i=0;i<times.Length;i++)
                {
                    timer.Restart();
                    Paint(i%6);
                    times[i]=timer.Elapsed.TotalMilliseconds;
                }
                Array.Sort(times);
                timer.Restart();
                for(int i=0;i<60;i++) Paint(4);
                log.WriteLine($"{PreviewIds[index]} first={first:F2} median={times[30]:F2} p95={times[56]:F2} redraw={timer.Elapsed.TotalMilliseconds/60:F2} ms");
            }
        }
        void AuditSkins(Slider slider)
        {
            var original = level;
            var hashes = new System.Collections.Generic.HashSet<string>();
            for (int index = 1; index < PreviewIds.Length; index++)
            {
                FitPreview(index);
                using var bmp = new Bitmap(Width, Height);
                for (int value = 0; value <= 100; value += 20)
                {
                    slider.AuditClick(index,value);
                    if (level != value) throw new Exception($"Theme click {index}: {value} => {level}");
                    slider.AnimateToLevel();
                    FinishTransition();
                    DrawPreview(bmp);
                    using var bytes = new MemoryStream();
                    bmp.Save(bytes, System.Drawing.Imaging.ImageFormat.Bmp);
                    bytes.Position = 0;
                    if (!hashes.Add(Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(bytes))))
                        throw new Exception($"Duplicate skin render {PreviewIds[index]} {value}");
                }
                bmp.Save(PreviewIds[index]+".png");
                var handle = Handle;
                int forms = Application.OpenForms.Count;
                ReportUpdate(63);
                if (slider.Visible || voice.Visible || Handle != handle || Application.OpenForms.Count != forms)
                    throw new Exception("Update must stay inside MicFilter");
                DrawToBitmap(bmp,ClientRectangle);
                bmp.Save("update-"+PreviewIds[index]+".png");
                ReportUpdate(100);
                ReportUpdate(-1);
                if (!slider.Visible || level != 100) throw new Exception("Update recovery");
            }
            level = original;
            FitPreview(0);
            slider.AnimateToLevel();
            FinishTransition();
            Console.WriteLine("30 distinct theme renders and return to Orbit OK");
        }
        void Press(int x, int y)
        {
            var e = new MouseEventArgs(MouseButtons.Left, 1, Px(x), Px(y), 0);
            OnMouseDown(e); OnMouseUp(e); Application.DoEvents();
        }
        void AuditAnimation(Slider dial)
        {
            var watch = new System.Diagnostics.Stopwatch();
            void WaitForEnd(string label, Func<bool> running)
            {
                bool started = running();
                watch.Restart();
                while (running() && watch.ElapsedMilliseconds < 1200)
                {
                    Application.DoEvents();
                    System.Threading.Thread.Sleep(1);
                }
                if (running()) throw new InvalidOperationException("Animation did not stop: "+label);
                Console.WriteLine(label + (started ? $" settled {watch.ElapsedMilliseconds} ms" : " disabled by system"));
            }
            using var process = System.Diagnostics.Process.GetCurrentProcess();
            var clock = System.Diagnostics.Stopwatch.StartNew();
            var cpu = process.TotalProcessorTime;
            previewing = false;
            busy = true;
            try
            {
                ToggleRaw();
                if (level != 0) throw new Exception("Delayed audio setting");
                WaitForEnd("Bypass", () => transition.Enabled || dial.IsAnimating);
                ToggleRaw();
                WaitForEnd("Dial", () => transition.Enabled || dial.IsAnimating);
                Preferences(true);
                WaitForEnd("Preferences", () => transition.Enabled);
                Preferences(false);
                WaitForEnd("Home", () => transition.Enabled);
                Pick();
                WaitForEnd("Picker", () => list.IsAnimating);
                list.Close();
                for(int index=1;index<PreviewIds.Length;index++)
                {
                    ApplySkin(index);
                    SyncFeedback();
                    if (MotionAllowed && !dial.SceneActive) throw new Exception("Inactive theme "+index);
                    ToggleRaw();
                    if(level != 0) throw new Exception("Delayed bypass");
                    Application.DoEvents();
                    ToggleRaw();
                    Preferences(true);
                    if (dial.IsAnimating || dial.SceneActive) throw new Exception("Scene behind settings");
                    Preferences(false);
                    Conceal();
                    if (feedback.Enabled || dial.SceneActive || dial.IsAnimating) throw new Exception("Hidden scene");
                    RestorePanel();
                    if (MotionAllowed && !dial.SceneActive) throw new Exception("Scene did not resume");
                }
                ApplySkin(0);
                Console.WriteLine("All themed scenes pause and resume OK");
                ToggleRaw(); ToggleRaw();
                Preferences(true); Preferences(false); Conceal();
                if (feedback.Enabled || LevelMeter.Enabled || transition.Enabled || dial.IsAnimating || list.IsAnimating || followPointer || slide != 0)
                    throw new Exception("Background animation");
                Console.WriteLine("Rapid changes and background stop OK");
                Console.WriteLine($"UI sequence: {clock.ElapsedMilliseconds} ms elapsed, {(process.TotalProcessorTime-cpu).TotalMilliseconds:F1} ms process CPU");
                cpu = process.TotalProcessorTime;
                clock.Restart();
                while (clock.ElapsedMilliseconds < 1000)
                {
                    Application.DoEvents();
                    System.Threading.Thread.Sleep(30);
                }
                Console.WriteLine($"Hidden UI test (no audio worker): {(process.TotalProcessorTime-cpu).TotalMilliseconds:F1} ms process CPU in {clock.ElapsedMilliseconds} ms");
            }
            finally { previewing = true; busy = false; list.Opacity = 0; }
        }
        void AuditFeedback(Slider dial)
        {
            var positions = new[]{new Point(-400,27),new Point(38,-400),new Point(38,27),
                new Point(38,500),new Point(550,27)};
            using var sheet = new Bitmap(140,35);
            using var g = Graphics.FromImage(sheet);
            g.Clear(Graphite);
            for(int i=0;i<positions.Length;i++){
                var (x,y)=Direction(positions[i]);
                Pixel.Logo(g,new Rectangle(i*28,0,28,35),x,y);
            }
            for(int i=0;i<5;i++){
                if(i==2)continue;
                int different=0;
                for(int y=0;y<35;y++)for(int x=0;x<28;x++)
                    if(sheet.GetPixel(i*28+x,y)!=sheet.GetPixel(56+x,y)){
                        if(x<9 || x>18 || y<8 || y>16)throw new Exception("Body moved");
                        different++;
                    }
                if(different<5)throw new Exception("Missing gaze "+i);
            }
            sheet.Save("gaze.png");
            if(LevelMeter.Scale(.0001f)!=0 || LevelMeter.Scale(.001f)!=0 || LevelMeter.Scale(.01f)<.32f || LevelMeter.Scale(1)!=1)
                throw new Exception("Meter range");
            LevelMeter.Enable(false);
            LevelMeter.Observe([1,1]);
            if(LevelMeter.Take()!=0)throw new Exception("Hidden meter");
            LevelMeter.Enable(true);
            LevelMeter.Observe([-.5f,-.5f]);
            LevelMeter.Observe([.25f,.25f]);
            if(LevelMeter.Take()!=.5f || LevelMeter.Take()!=0)throw new Exception("Peak hold");
            LevelMeter.Observe([.00001f,.00001f]);
            if(LevelMeter.Take()!=0)throw new Exception("PCM silence");
            LevelMeter.Observe([.045f,.045f]);
            dial.ReadMeter();
            using var bmp = new Bitmap(Width,Height);
            DrawToBitmap(bmp,ClientRectangle);
            bmp.Save("meter.png");
            dial.ResetMeter();
            LevelMeter.Enable(false);
            Console.WriteLine("Peak hold, output levels and four gaze directions OK");
        }

        public void Audit()
        {
            settings = Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString(), "test.txt");
            var slider = (Slider)Controls[0];
            void CheckMouseOnly(Control target)
            {
                if (!TopMost) throw new Exception("TopMost disabled");
                foreach (int id in new[] { 0x100, 0x101, 0x102, 0x104, 0x105, 0x106, 0x109 })
                {
                    var key = Message.Create(target.Handle, id, (int)Keys.Space, 0);
                    if (!Application.FilterMessage(ref key)) throw new Exception("Keyboard message passed " + id);
                }
                foreach (int id in new[] { 0x200, 0x201, 0x202, 0x20a })
                {
                    var pointer = Message.Create(target.Handle, id, 0, 0);
                    if (Application.FilterMessage(ref pointer)) throw new Exception("Mouse message lost " + id);
                }
            }
            CheckMouseOnly(this);
            CheckMouseOnly(slider);
            AuditSkins(slider);
            for (int i=1; i<=PreviewIds.Length; i++)
            {
                Preferences(true);
                Press(260,180);
                if (!languages.Visible || languages.Items.Count != PreviewIds.Length) throw new Exception("Theme menu");
                languages.Items[i%PreviewIds.Length].PerformClick();
                Application.DoEvents();
                if (skin != i%PreviewIds.Length || preferences || !slider.Visible) throw new Exception("Theme selection");
            }
            Console.WriteLine("Live switching from Settings across six themes OK");
            slider.AuditSlider();
            AuditFeedback(slider);
            FinishTransition();
            Press(280,191); if (level != 0) throw new Exception("Raw");
            Press(280,191); if (level != 100) throw new Exception("Restore");
            Press(294,32);
            if (slider.Visible || !voice.Visible) throw new Exception("Settings");
            CheckMouseOnly(voice.Controls[0]);
            foreach(var code in Labels.Keys)
            {
                Translate(code);
                using var capture = new Bitmap(Width,Height);
                DrawToBitmap(capture,ClientRectangle);
                capture.Save("settings-"+code+".png");
                ReportUpdate(63);
                using var shot = new Bitmap(Width,Height);
                DrawToBitmap(shot,ClientRectangle);
                shot.Save("update-"+code+".png");
                ReportUpdate(-1);
            }
            Translate("fr");
            Press(294,32);
            if (!slider.Visible || voice.Visible) throw new Exception("Home");
            Console.WriteLine("Raw, settings and 7 languages OK");

            AuditAnimation(slider);
            if (slider.IsAnimating || followPointer || transition.Enabled || list.IsAnimating || languages.IsAnimating) throw new Exception("Hidden animation");
            RestorePanel(); var start = Bounds;
            busy = true;
            CheckMouseOnly(list);
            CheckMouseOnly(languages);
            Console.WriteLine("Topmost and local keyboard filter OK");
            var selected = source;
            for (int n = 0; n < 20; n++)
            {
                Press(277, 130); if (!list.Visible) throw new Exception("open");
                list.Close(ToolStripDropDownCloseReason.AppClicked);
                Dismissed(ToolStripDropDownCloseReason.AppClicked, Physical(277, 130), GetMessageTime());
                Press(277, 130); if (list.Visible) throw new Exception("reopened");
                Press(277, 130); if (!list.Visible) throw new Exception("third click");
                Press(277, 130); if (list.Visible) throw new Exception("toggle");
            }
            if (source != selected) throw new Exception("selection changed");
            Console.WriteLine("20 picker cycles OK");
            busy = false;
            int miniCount = 0;
            Resize += (_, _) => { if (WindowState == FormWindowState.Minimized) miniCount++; };
            void Expect(bool v) { Application.DoEvents(); if (Visible != v || WindowState != FormWindowState.Normal || Bounds != start || IsDisposed || !TopMost || !ShowInTaskbar) throw new Exception("Window state " + Bounds + WindowState + " " + Visible); }
            for (int i = 0; i < 100; i++)
            {
                if (Hit(Physical(294, 32)) != 2 || Hit(Physical(330, 32)) != 7) throw new Exception("Old button");
                Press(366, 32); Expect(false); Toggle(); Expect(true);
                Toggle(); Expect(false); Toggle(); Expect(true);
                Close(); Expect(false); RestorePanel(); Expect(true);
                RestorePanel(); Expect(true);
            }
            if (miniCount != 0) throw new Exception("minimized");
            Console.WriteLine("300 hide cycles, no unintended minimize, " + start);
            void ExpectMinimized()
            {
                Application.DoEvents();
                if (!Visible || PanelVisible || !ShowInTaskbar || WindowState != FormWindowState.Minimized ||
                    feedback.Enabled || LevelMeter.Enabled || transition.Enabled || slider.IsAnimating)
                    throw new Exception("Taskbar minimize " + WindowState);
            }
            Press(330,32); ExpectMinimized(); Toggle(); Expect(true);
            var msg = Message.Create(Handle, 0x112, 0xf020, 0);
            WndProc(ref msg); ExpectMinimized();
            msg = Message.Create(Handle, 0x112, 0xf120, 0);
            WndProc(ref msg); Expect(true);
            Press(294,32); start = Bounds; Press(330,32); ExpectMinimized(); RestorePanel(); Expect(true);
            if (!preferences) throw new Exception("Settings lost on restore");
            Press(294,32);
            Console.WriteLine("Taskbar, minimize button, restore, tray and settings OK");
            var original = Location;
            Location = new Point(original.X + 21, original.Y + 16); Remember(); var old = Location;
            using var next = new Panel4 { Opacity = 0 }; next.RestorePanel();
            if (next.Location != old) throw new Exception("position");
            next.Conceal(); File.WriteAllText(PosFile, "-30000,40000");
            using var other = new Panel4 { Opacity = 0 }; other.RestorePanel();
            // The pointer can move to another monitor while the test is running.
            var area = Screen.FromRectangle(other.Bounds).WorkingArea;
            var center = new Point(area.Left + (area.Width-other.Width)/2, area.Top + (area.Height-other.Height)/2);
            if (other.Location != center) throw new Exception("fallback " + other.Bounds + " vs " + center);
            Console.WriteLine("Saved position and missing screen OK");
            File.Delete(PosFile);
            File.Delete(settings);
            Directory.Delete(Path.GetDirectoryName(settings));
        }
    }
}
