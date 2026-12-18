using System;
using System.Windows.Forms;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.Threading.Tasks;
using System.IO;
using NAudio.CoreAudioApi;
partial class Host
{
    // Both the selected microphone and menu rows use the same 40-unit grid.
    static void DrawMicrophone(Graphics g, Color color)
    {
        using var pen = new Pen(color, 1.6f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round };
        g.DrawArc(pen, 16, 11, 7, 7, 180, 180);
        g.DrawArc(pen, 16, 15, 7, 7, 0, 180);
        g.DrawLine(pen, 16, 14, 16, 19);
        g.DrawLine(pen, 23, 14, 23, 19);
        g.DrawArc(pen, 13, 12, 13, 13, 0, 180);
        g.DrawLine(pen, 19.5f, 25, 19.5f, 28);
    }

    class Surface : ToolStripRenderer
    {
        protected override void OnRenderToolStripBackground(ToolStripRenderEventArgs e) => e.Graphics.Clear(e.ToolStrip.BackColor);
        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e)
        {
            using var pen = new Pen(Color.FromArgb(65, 65, 67)); e.Graphics.DrawRectangle(pen, 0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1);
        }
        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e) { using var p = new Pen(Color.FromArgb(60, 60, 62)); e.Graphics.DrawLine(p, 12, 3, e.Item.Width - 12, 3); }
    }
    class Popup : ContextMenuStrip
    {
        [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h, int a, ref int v, int n);
        readonly System.Windows.Forms.Timer fade = new() { Interval = 15 };
        long start;
        bool animate;
        public bool IsAnimating => fade.Enabled;
        public Popup()
        {
            ShowImageMargin = false; ShowCheckMargin = false; Padding = new Padding(5);
            BackColor = Color.FromArgb(33, 33, 35); ForeColor = ivory;
            Renderer = new Surface(); DoubleBuffered = true;
            Opening += (_, _) =>
            {
                SizeRows();
                // SPI_GETCLIENTAREAANIMATION also honours Windows' reduced motion setting.
                animate = MotionAllowed && Items.Count != 0 && Items[0] is Row { IsChoice: true }
                    && SystemInformation.IsMenuAnimationEnabled;
                if (!previewing) Opacity = animate ? .54 : 1;
            };
            Opened += (_, _) =>
            {
                if (!animate || !Visible) return;
                start = Environment.TickCount64;
                fade.Start();
            };
            VisibleChanged += (_, _) => { if (!Visible) fade.Stop(); };
            fade.Tick += (_, _) =>
            {
                double remaining = 1 - (Environment.TickCount64 - start) / 120d;
                if (!Visible || remaining <= 0)
                {
                    fade.Stop();
                    if (Visible) Opacity = 1;
                    return;
                }
                Opacity = 1 - .46 * remaining * remaining;
            };
        }
        protected override void Dispose(bool disposing)
        {
            if (disposing) fade.Dispose();
            base.Dispose(disposing);
        }
        protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); int c = 2; DwmSetWindowAttribute(Handle, 33, ref c, 4); }
        public void SizeRows()
        {
            foreach (ToolStripItem item in Items) if (item is Row row) row.Fit(DeviceDpi / 96f);
        }
        public Row AddRow(string text, int kind, EventHandler click) { MinimumSize = new Size(kind == 0 ? 360 : kind == 5 ? 194 : 268, 0); var r = new Row(text, kind); if (click != null) r.Click += click; Items.Add(r); r.Fit(DeviceDpi / 96f); return r; }
    }
    class Row : ToolStripMenuItem
    {
        readonly int kind;
        public bool IsChoice => kind is 0 or 5 or 6;
        public void Fit(float scale)
        {
            Size = new Size((int)Math.Round((kind == 0 ? 350 : kind == 5 ? 184 : 258) * scale), (int)Math.Round(40 * scale));
        }
        public Row(string name, int type) : base(name) { kind = type; AutoSize = false; Size = new Size(type == 0 ? 350 : 258, 40); Margin = Padding.Empty; Padding = Padding.Empty; ToolTipText = name; AccessibleName = name; }
        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            float scale = Height / 40f;
            g.ScaleTransform(scale, scale);
            int width = (int)Math.Round(Width / scale);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            bool active = Selected && Enabled;
            if (active || Checked && IsChoice)
            {
                using var b = new SolidBrush(active ? Color.FromArgb(56, 56, 58) : Color.FromArgb(44, 44, 46));
                using var shape = new GraphicsPath(); int w = width - 1, h = 37;
                shape.AddArc(0, 1, 12, 12, 180, 90); shape.AddArc(w - 12, 1, 12, 12, 270, 90); shape.AddArc(w - 12, h - 12, 12, 12, 0, 90); shape.AddArc(0, h - 12, 12, 12, 90, 90); shape.CloseFigure(); g.FillPath(b, shape);
            }
            var color = !Enabled ? Color.FromArgb(160, 160, 162) : ivory;
            using var pen = new Pen(color, 1.6f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round };
            using var font = new Font(Checked && kind == 0 ? "Segoe UI Semibold" : "Segoe UI", 14 * scale, FontStyle.Regular, GraphicsUnit.Pixel);
            TextRenderer.DrawText(g, Text, font, new Rectangle((int)(39 * scale), 0, Width - (int)(80 * scale), Height), color, TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
            if (kind == 5)
            {
                g.ResetTransform();
                Pixel.Flag(g,new Rectangle((int)(7*scale),(int)(12*scale),(int)(24*scale),(int)(16*scale)),(string)Tag);
                g.ScaleTransform(scale,scale);
                if (Checked) g.DrawLines(pen,new[]{new Point(width-28,20),new Point(width-24,24),new Point(width-16,15)});
            }
            else if (kind == 0)
            {
                DrawMicrophone(g, color);
                if (Checked) g.DrawLines(pen, new[] { new Point(width - 28, 20), new Point(width - 24, 24), new Point(width - 16, 15) });
            }
            else if (kind == 6)
            {
                g.DrawEllipse(pen, 12, 12, 16, 16);
                if (Checked) g.FillEllipse(Brushes.White,16,16,8,8);
            }
            else if (kind == 4)
            {
                g.DrawArc(pen, 11, 12, 17, 17, 180, 180);
                g.DrawRectangle(pen, 11, 20, 4, 7);
                g.DrawRectangle(pen, 24, 20, 4, 7);
            }
            else if (kind == 1)
            {
                using var icon = Logo();
                g.DrawIcon(icon, new Rectangle(8, 8, 24, 24));
            }
            else if (kind == 2)
            {
                using var brush = new SolidBrush(color); for (int i = 0; i < 4; i++) g.FillRectangle(brush, 13 + i % 2 * 8, 13 + i / 2 * 8, 6, 6);
                using var track = new Pen(Checked ? ivory : Color.DimGray, 15) { StartCap = LineCap.Round, EndCap = LineCap.Round }; g.DrawLine(track, width - 32, 20, width - 18, 20);
                g.FillEllipse(Checked ? Brushes.Black : Brushes.White, Checked ? width - 23 : width - 37, 15, 10, 10);
            }
            else { g.DrawArc(pen, 13, 13, 14, 14, -54, 288); g.DrawLine(pen, 20, 10, 20, 19); }
        }
    }
    partial class Panel4
    {
        Popup list = new();
        [DllImport("user32.dll")] static extern int GetMessageTime();
        int? dismissal;
        bool skipPicker;
        void Dismissed(ToolStripDropDownCloseReason reason, Point point, int time)
        {
            dismissal = reason == ToolStripDropDownCloseReason.AppClicked && Hit(point) == 1 ? time : null;
        }
        void PickerDown(int time)
        {
            skipPicker = dismissal == time || list.Visible;
            dismissal = null;
            if (list.Visible) list.Close();
        }
        bool busy, ready;
        int lastScan = -1;
        string snapshot = "";
        void Pick()
        {
            if (list.Visible) { list.Close(); return; }
            if (!ready && list.Items.Count == 0) list.AddRow(L(37), 0, null).Enabled = false;
            foreach (ToolStripItem item in list.Items) if (item is Row r && r.Tag is string id) r.Checked = id == source;
            dismissal = null;
            list.Show(this, Physical(select.Right, select.Bottom+5), ToolStripDropDownDirection.BelowLeft);
            Scan();
        }
        async void Scan()
        {
            int version = System.Threading.Volatile.Read(ref inventoryVersion);
            if (busy || IsDisposed || lastScan == version) return;
            busy = true;
            try
            {
                var items = await Task.Run(() =>
                {
                    var a = new List<(string id, string name)>();
                    using var en = new MMDeviceEnumerator();
                    foreach (var d in en.EnumerateAudioEndPoints(DataFlow.Capture, DeviceState.Active))
                    {
                        using (d) { try { if (Allowed(d)) a.Add((d.ID, EndpointNames.Read(d).Label)); } catch { } }
                    }
                    return a;
                });
                if (!IsDisposed) { lastScan = version; Populate(items); }
            }
            catch { if (!ready && !IsDisposed) Populate(new()); }
            finally
            {
                busy = false;
                if (!IsDisposed && list.Visible && version != System.Threading.Volatile.Read(ref inventoryVersion)) Scan();
            }
        }
        void Populate(List<(string id, string name)> items)
        {
            string stamp = string.Join("|", items);
            if (ready && stamp == snapshot) return;
            ready = true; snapshot = stamp;
            list.SuspendLayout();
            try
            {
                while (list.Items.Count > 0) list.Items[0].Dispose();
                if (items.Count > 0) items.Insert(0, ("", L(27)));
                foreach (var (id, name) in items)
                {
                    var row = list.AddRow(name, 0, (_, _) =>
                    {
                        if (source == id && status.StartsWith("Actif")) return;
                        source = id; mic = name; status = "Connexion…"; change.Set(); Invalidate(); RefreshUi?.Invoke();
                        Save(); try { WritePreference(config, id); } catch { status = "Choix non enregistré"; }
                    });
                    row.Tag = id; row.Checked = id == source;
                }
                if (items.Count == 0) list.AddRow(L(30), 0, null).Enabled = false;
            }
            finally { list.ResumeLayout(true); }
        }
        protected override void Dispose(bool d) { if (d) { languages.Dispose(); list.Dispose(); } base.Dispose(d); }
        public void Preview()
        {
            Populate(new() { ("1", "Microphone (USB)"), ("2", "Microphone (NVIDIA Broadcast)"), ("3", "Microphone (Yeti Classic)") });
            Snapshot(list, "devices.png");
            bool enabled = true, opened = false, exited = false, listened = false;
            using var p = new Popup();
            ConfigureMenu(p, () => opened = true, () => exited = true, value => enabled = value ?? enabled, () => listened = true);
            Snapshot(p, "tray.png");
            if (p.Items.Count != 5) throw new Exception("Menu absent");
            p.Items[0].PerformClick();
            p.Items[2].PerformClick();
            if (!opened || enabled) throw new Exception("Menu démarrage");
            p.Items[2].PerformClick();
            p.Items[1].PerformClick();
            p.Items[4].PerformClick();
            if (!enabled || !exited || !listened) throw new Exception("Menu quitter");
            Console.WriteLine("Tray actions OK (simulated startup setting)");
        }
        static void Snapshot(Popup p, string path)
        {
            p.Opacity = 0; p.Show(0, 0); Application.DoEvents(); using var bmp = new Bitmap(p.Width, p.Height); p.DrawToBitmap(bmp, p.ClientRectangle); bmp.Save(path); p.Close();
        }
    }
}
