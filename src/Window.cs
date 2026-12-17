using System;
using System.Drawing;
using System.IO;
using System.Windows.Forms;
using System.Threading;
partial class Host
{
    partial class Panel4
    {
        bool positioned;
        public bool PanelVisible => Visible && WindowState != FormWindowState.Minimized;

        void SyncWindow()
        {
            if (!PanelVisible)
            {
                FinishTransition();
                ((Slider)Controls[0]).Settle();
                if (list.Visible) list.Close();
                if (languages.Visible) languages.Close();
                hover = 0;
            }
            gazeX = gazeY = 0;
            followPointer = PanelVisible && MotionAllowed;
            SyncFeedback();
        }

        string PosFile => Path.ChangeExtension(settings, "position");
        public void RestorePanel()
        {
            _ = Handle;
            if (WindowState == FormWindowState.Minimized) WindowState = FormWindowState.Normal;
            Fit();
            if (!positioned)
            {
                var a = Screen.FromPoint(Cursor.Position).WorkingArea;
                Location = new Point(a.Left + (a.Width - Width) / 2, a.Top + (a.Height - Height) / 2);
                try
                {
                    string[] xy = File.ReadAllText(PosFile).Split(',');
                    if (xy.Length == 2 && int.TryParse(xy[0], out int x) && int.TryParse(xy[1], out int y))
                    {
                        var r = new Rectangle(x, y, Width, Height);
                        if (Screen.FromRectangle(r).WorkingArea.Contains(r)) Location = r.Location;
                    }
                }
                catch { }
                positioned = true;
            }
            KeepVisible();
            if (!Visible) { Show(); Invalidate(true); }
            BringToFront(); Activate(); Controls[0].Focus();
        }
        void KeepVisible()
        {
            if (WindowState == FormWindowState.Minimized) return;
            var screen = Screen.FromRectangle(Bounds).WorkingArea;
            Location = new Point(Math.Clamp(Left, screen.Left, Math.Max(screen.Left, screen.Right - Width)), Math.Clamp(Top, screen.Top, Math.Max(screen.Top, screen.Bottom - Height)));
        }
        void Remember()
        {
            if (WindowState != FormWindowState.Normal) return;
            try { WritePreference(PosFile, Left + "," + Top); } catch { }
        }
        public void Conceal()
        {
            moving = false; Capture = false; hover = 0; Cursor = Cursors.Default;
            if (list.Visible) list.Close();
            if (preferences) Preferences(false);
            Hide();
        }
        public void Toggle() { if (PanelVisible) Conceal(); else RestorePanel(); }
        protected override void WndProc(ref Message m)
        {
            base.WndProc(ref m);
            if (m.Msg == 0x7e && PanelVisible) KeepVisible();
        }
        protected override void OnMouseCaptureChanged(EventArgs e) { base.OnMouseCaptureChanged(e); if (!Capture && moving) { moving = false; Remember(); } }
    }
}
