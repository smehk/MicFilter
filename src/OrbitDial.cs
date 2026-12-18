using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.IO;
using System.Windows.Forms;

partial class Host
{
    sealed partial class Slider : Control
    {
        const int Step = 20;
        const double Start = 143, Sweep = 254, DurationMs = 165;
        static readonly PointF[] Inner = new PointF[51], Outer = new PointF[51];
        static readonly Color Quiet = Color.FromArgb(87, 88, 93);
        readonly System.Windows.Forms.Timer motion = new() { Interval = 15 };
        double previousLean;
        double displayed = level, origin = level, angle, lastAngle;
        int target = level, wheelDelta;
        long started;
        bool dragging, auditMotion;
        Font number;
        float transmitted;
        long sampled;
        static readonly Color Track = Color.FromArgb(55, 56, 59);

        public void ResetMeter()
        {
            LevelMeter.Take();
            transmitted = 0;
            sampled = Stopwatch.GetTimestamp();
            Invalidate();
        }

        public void ReadMeter()
        {
            var peak = LevelMeter.Take();
            long now = Stopwatch.GetTimestamp();
            float decay = (float)Stopwatch.GetElapsedTime(sampled, now).TotalSeconds * 3.8f;
            sampled = now;
            float next = Math.Max(LevelMeter.Scale(peak), transmitted - decay);
            if (next == transmitted) return;
            transmitted = next;
            if (Skin == 0) Invalidate();
            else InvalidateMeter();
        }

        void DrawMeter(Graphics g,Pen pen)
        {
            const float r=57;
            void Arc(float amount,Color color,float width)
            {
                if(amount<=0)return;
                pen.Width=width;
                pen.Color=color;
                g.DrawArc(pen,90-r,88-r,r*2,r*2,(float)Start,(float)Sweep*amount);
            }
            Arc(1,Track,3);
            Arc(transmitted,ivory,4);
        }


        static Slider()
        {
            for (int i = 0; i <= 50; i++)
            {
                Inner[i] = Polar(i * 2, i % 10 == 0 ? 65 : 70);
                Outer[i] = Polar(i * 2, 78);
            }
        }

        public Slider()
        {
            DoubleBuffered = true;
            ResizeRedraw = true;
            AccessibleRole = AccessibleRole.Slider;
            TabStop = true;
            Cursor = Cursors.Hand;
            motion.Tick += (_, _) => Advance(Stopwatch.GetElapsedTime(started).TotalMilliseconds);
        }

        static PointF Polar(double percent, float radius)
        {
            double radians = (Start + Sweep * percent / 100) * Math.PI / 180;
            return new PointF(90 + radius * (float)Math.Cos(radians), 88 + radius * (float)Math.Sin(radians));
        }

        public bool IsAnimating => motion.Enabled;

        public void Settle()
        {
            motion.Stop();
            lean = 0;
            displayed = origin = target = level;
            Invalidate();
        }

        public void AnimateToLevel()
        {
            ResetMeter();
            // SPI_GETCLIENTAREAANIMATION follows the user's Windows motion setting.
            if (!Visible || (!auditMotion && !MotionAllowed))
            {
                Settle();
                return;
            }
            if (target == level && motion.Enabled) return;
            previousLean = lean;
            target = level;
            origin = displayed;
            started = Stopwatch.GetTimestamp();
            if (target == origin) Settle();
            else motion.Start();
        }

        internal void SampleMotion(int from,int to,double elapsed,double clock)
        {
            previousLean = 0;
            level = target = to;
            origin = from;
            AnimateScene(clock);
            Advance(elapsed);
        }

        void Advance(double elapsed)
        {
            double duration = Skin == 0 ? DurationMs : 310;
            if (elapsed >= (Skin == 0 ? duration : 1250)) { Settle(); return; }
            double t = Math.Max(0,1 - elapsed / duration);
            double secondsSinceInput = elapsed / 1000;
            lean = (previousLean*Math.Cos(secondsSinceInput*15) +
                Math.Clamp((target-origin)/22.5,-1,1)*Math.Sin(secondsSinceInput*15))*Math.Exp(-3.7*secondsSinceInput);
            displayed = target + (origin - target) * t * t * t;
            Invalidate();
        }

        void SelectLevel(int value)
        {
            value = Math.Clamp(value, 0, 100);
            if (level == value) return;
            if (value == 0 && Parent is Panel4 panel) panel.previous = level;
            level = value;
            AnimateToLevel();
            Parent?.Invalidate();
            RefreshUi?.Invoke();
            AccessibilityNotifyClients(AccessibleEvents.ValueChange, -1);
            if (!dragging) Save();
        }

        // Logical angles start at the lower left and increase clockwise.
        bool AngleAt(Point point, out double degrees)
        {
            if (Skin == 1)
            {
                var p = Logical(point);
                double dx = p.X - 340, dy = p.Y - 249;
                degrees = (Math.Atan2(dy, dx) * 180 / Math.PI - 135 + 360) % 360;
                double rr = dx * dx + dy * dy;
                return rr >= 36 * 36 && (dragging || rr <= 145 * 145);
            }
            double x = point.X * 180d / Math.Max(1, Width) - 90;
            double y = point.Y * 168d / Math.Max(1, Height) - 88;
            degrees = (Math.Atan2(y, x) * 180 / Math.PI - Start + 360) % 360;
            return x * x + y * y >= 16 * 16;
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            base.OnMouseDown(e);
            if (e.Button != MouseButtons.Left) return;
            Focus();
            if (Skin is 2 or 3)
            {
                if (!LinearLevel(e.Location)) return;
                dragging = true;
                Capture = true;
                return;
            }
            if (!AngleAt(e.Location, out double initial)) return;
            double sweep = Skin == 1 ? 270 : Sweep;
            // Accept the entire end marker but ignore presses in the empty sector.
            if (initial > sweep + 7 && initial < 353) return;
            lastAngle = initial;
            angle = initial >= 353 ? 0 : Math.Min(initial, sweep);
            dragging = true;
            Capture = true;
            SelectLevel(Step * (int)Math.Round(angle * 5 / sweep, MidpointRounding.AwayFromZero));
        }

        void DragTo(Point point)
        {
            if (Skin is 2 or 3) { LinearLevel(point); return; }
            double sweep = Skin == 1 ? 270 : Sweep;
            if (!AngleAt(point, out double current)) return;
            // Unwrap deltas so crossing the bottom gap cannot jump to the opposite endpoint.
            double delta = Math.IEEERemainder(current - lastAngle, 360);
            lastAngle = current;
            angle = Math.Clamp(angle + delta, sweep - 360, 360);
            double value = Math.Clamp(angle / sweep * 100, 0, 100);
            if (Math.Abs(value - level) > 11)
                SelectLevel(Step * (int)Math.Round(value / Step, MidpointRounding.AwayFromZero));
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            if (dragging && Capture && e.Button == MouseButtons.Left) DragTo(e.Location);
        }

        protected override void OnMouseUp(MouseEventArgs e)
        {
            base.OnMouseUp(e);
            if (e.Button != MouseButtons.Left || !dragging) return;
            DragTo(e.Location);
            Capture = false;
            EndDrag();
        }

        void EndDrag()
        {
            if (!dragging) return;
            dragging = false;
            Save();
        }

        protected override void OnMouseCaptureChanged(EventArgs e)
        {
            base.OnMouseCaptureChanged(e);
            if (!Capture) EndDrag();
        }

        protected override void OnMouseWheel(MouseEventArgs e)
        {
            wheelDelta += e.Delta;
            int ticks = wheelDelta / SystemInformation.MouseWheelScrollDelta;
            wheelDelta %= SystemInformation.MouseWheelScrollDelta;
            if (ticks != 0) SelectLevel(level + Step * ticks);
            if (e is HandledMouseEventArgs handled) handled.Handled = true;
        }

        protected override void OnVisibleChanged(EventArgs e)
        {
            base.OnVisibleChanged(e);
            if (!Visible) { EndDrag(); Settle(); }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            if (Parent is Panel4 panel && panel.skin > 0 && panel.art != null)
            {
                DrawTheme(g, panel);
                return;
            }
            g.ScaleTransform(Width / 180f, Height / 168f);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            using var pen = new Pen(ivory) { StartCap = LineCap.Round, EndCap = LineCap.Round };
            for (int i = 0; i <= 50; i++)
            {
                pen.Width = i % 10 == 0 ? 3 : 2;
                pen.Color = displayed > 0 && i * 2 <= displayed ? ivory : Quiet;
                g.DrawLine(pen, Inner[i], Outer[i]);
            }
            DrawMeter(g,pen);
            var point = Polar(displayed, 72);
            using var ink = new SolidBrush(ivory);
            g.FillEllipse(ink, point.X - 7, point.Y - 7, 14, 14);
            pen.Color = BackColor;
            pen.Width = 2;
            g.DrawEllipse(pen, point.X - 7, point.Y - 7, 14, 14);

            if (number == null)
            {
                number = new Font("Century Gothic", 32, FontStyle.Bold, GraphicsUnit.Pixel);
                if (!number.Name.Equals("Century Gothic", StringComparison.OrdinalIgnoreCase))
                {
                    number.Dispose();
                    number = new Font("Segoe UI", 32, FontStyle.Regular, GraphicsUnit.Pixel);
                }
            }
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            using var center = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center };
            // Only the readout interpolates. Audio uses the discrete level immediately.
            float travel = (float)Math.Clamp((target - displayed) / 20, -1, 1);
            ink.Color = Color.FromArgb(255 - (int)(Math.Abs(travel) * 65), ivory);
            g.DrawString((int)Math.Round(displayed) + " %", number, ink, new PointF(90, 84 + travel * 4), center);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) { DisposeSatin(); motion.Dispose(); number?.Dispose(); }
            base.Dispose(disposing);
        }

        public void AuditSlider()
        {
            MouseEventArgs At(double percent)
            {
                var point = Polar(percent, 72);
                return new MouseEventArgs(MouseButtons.Left, 1, (int)Math.Round(point.X * Width / 180),
                    (int)Math.Round(point.Y * Height / 168), 0);
            }
            void Verify(int expected)
            {
                Advance(DurationMs);
                if (level != expected || displayed != expected || IsAnimating || File.ReadAllText(settings) != expected.ToString())
                    throw new Exception("Orbit settle/save " + expected);
            }

            auditMotion = true;
            try
            {
                foreach (int value in new[] { 0, 20, 40, 60, 80, 100, 80, 60, 40, 20, 0 })
                {
                    var press = At(value);
                    OnMouseDown(press);
                    if (level != value) throw new Exception("Orbit first click");
                    OnMouseUp(press);
                    Verify(value);
                }
                OnMouseDown(At(0));
                for (int p = 5; p <= 100; p += 5) OnMouseMove(At(p));
                if (level != 100 || !IsAnimating) throw new Exception("Orbit drag");
                Advance(60);
                if (displayed <= 0 || displayed >= 100) throw new Exception("Orbit motion");
                using var frame = new Bitmap(Width, Height);
                DrawToBitmap(frame, ClientRectangle);
                frame.Save("wake.png");
                for (int p = 105; p <= 145; p += 5) OnMouseMove(At(p));
                OnMouseUp(At(145));
                Verify(100);
                OnKeyDown(new KeyEventArgs(Keys.Left));
                Verify(100);
                OnMouseWheel(new MouseEventArgs(MouseButtons.None, 0, 0, 0, -SystemInformation.MouseWheelScrollDelta));
                Verify(80);
                OnMouseWheel(new MouseEventArgs(MouseButtons.None, 0, 0, 0, SystemInformation.MouseWheelScrollDelta));
                Verify(100);
                Console.WriteLine("Orbit: click, drag, dead zone, keyboard ignored, wheel, settle and persistence OK");
            }
            finally { auditMotion = false; Settle(); }
        }
    }
}
