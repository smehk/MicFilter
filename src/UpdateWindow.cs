using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

partial class Host
{
    sealed class UpdateWindow : Form
    {
        readonly Timer animate = new() { Interval = 16 };
        readonly string title;
        int target;
        float shown;
        public UpdateWindow()
        {
            title = language switch
            {
                "fr" => "Mise à jour en cours…",
                "de" => "Update läuft…",
                "es" => "Actualizando…",
                "pt" => "Atualizando…",
                "it" => "Aggiornamento in corso…",
                "tr" => "Güncelleniyor…",
                _ => "Updating…"
            };
            Text = Brand.Name + " · " + title;
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.CenterParent;
            ShowInTaskbar = false;
            TopMost = true;
            DoubleBuffered = true;
            BackColor = Graphite;
            AutoScaleMode = AutoScaleMode.Dpi;
            AutoScaleDimensions = new SizeF(96,96);
            ClientSize = new Size(352,108);
            animate.Tick += (_,_) =>
            {
                shown += (target-shown)*.36f;
                if (target-shown < .4f) { shown = target; animate.Stop(); }
                Invalidate();
            };
            Disposed += (_,_) => animate.Dispose();
        }
        public void Report(int percent)
        {
            target = Math.Clamp(percent,0,100);
            if (MotionAllowed && target < 100) animate.Start();
            else { animate.Stop(); shown = target; Invalidate(); }
        }
        protected override void OnPaint(PaintEventArgs e)
        {
            var g=e.Graphics;
            float s=ClientSize.Width/352f;
            int D(int n) => (int)Math.Round(n*s);
            g.SmoothingMode=SmoothingMode.AntiAlias;
            Pixel.Logo(g,new Rectangle(D(21),D(21),D(26),D(33)),0,0);
            OrbitText(g,title,new Rectangle(D(60),D(20),D(214),D(35)),15*s,ivory,false,true);
            OrbitText(g,target+" %",new Rectangle(D(276),D(20),D(58),D(35)),14*s,ivory,true);
            using var pen = new Pen(Color.FromArgb(68,68,71),D(5)){StartCap=LineCap.Round,EndCap=LineCap.Round};
            g.DrawLine(pen,D(24),D(77),D(328),D(77));
            pen.Color=ivory;
            if(shown>0) g.DrawLine(pen,D(24),D(77),D(24)+D(304)*shown/100,D(77));
        }
    }
}
