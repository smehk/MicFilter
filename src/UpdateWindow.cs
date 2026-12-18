using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

partial class Host
{
    partial class Panel4
    {
        int updatePercent = -1;
        float updateShown;
        Timer updateTimer;

        internal void ReportUpdate(int value)
        {
            if (value == updatePercent) return;
            bool entering = updatePercent < 0;
            updatePercent = value;
            if (entering || value < 0)
            {
                list.Close();
                languages.Close();
                FinishTransition();
                Controls[0].Visible = value < 0 && !preferences;
                voice.Visible = value < 0 && preferences;
                SyncFeedback();
            }
            if (value < 0 || value >= 100 || !PanelVisible || !MotionAllowed)
            {
                updateTimer?.Stop();
                updateShown = Math.Max(0,value);
            }
            else
            {
                if (updateTimer == null)
                {
                    updateTimer = new Timer { Interval = 16 };
                    Disposed += (_,_) => updateTimer.Dispose();
                    updateTimer.Tick += (_,_) =>
                    {
                        updateShown += (updatePercent - updateShown)*.36f;
                        if (!PanelVisible || Math.Abs(updatePercent-updateShown)<.4f)
                        {
                            updateShown = updatePercent;
                            updateTimer.Stop();
                        }
                        if (PanelVisible) Invalidate();
                    };
                }
                updateTimer.Start();
            }
            Invalidate();
        }

        void PaintUpdate(Graphics g)
        {
            var (title, stage) = language switch
            {
                "fr" => ("Mise à jour en cours…","Vérification…"),
                "de" => ("Update läuft…","Überprüfung…"),
                "es" => ("Actualizando…","Verificando…"),
                "pt" => ("Atualizando…","Verificando…"),
                "it" => ("Aggiornamento in corso…","Verifica…"),
                "tr" => ("Güncelleniyor…","Doğrulanıyor…"),
                _ => ("Updating…","Verifying…")
            };
            bool themed = !preferences && skin != 0;
            bool pink = themed && art.Background.GetBrightness() > .7f;
            Color ink = pink ? Color.FromArgb(101,45,70) : ivory;
            if (themed) g.DrawImageUnscaled(art.Trim(ClientSize),0,0);
            else g.Clear(Graphite);
            int w = Logical(new Point(ClientSize.Width,0)).X;
            int y = (int)(ClientSize.Height / ScaleFactor / 2) + 12;
            if (themed) g.DrawImage(art.Mark,R(23,20,60,38));
            else Pixel.Logo(g,R(24,15,28,35),0,0);
            OrbitText(g,Brand.Name,R(themed?87:62,themed?22:14,180,37),20*ScaleFactor,ink,false,true,true);
            using var pen = new Pen(ink,1.5f*ScaleFactor){StartCap=LineCap.Round,EndCap=LineCap.Round};
            int x = close.X+18;
            g.DrawLine(pen,Physical(x-5,27),Physical(x+5,37));
            g.DrawLine(pen,Physical(x+5,27),Physical(x-5,37));
            g.DrawLine(pen,Physical(x-41,33),Physical(x-31,33));
            OrbitText(g,title,R(34,y-40,w-148,36),17*ScaleFactor,ink,false,true);
            OrbitText(g,updatePercent+" %",R(w-101,y-40,76,36),16*ScaleFactor,ink,true);
            pen.Width=Px(6);
            pen.Color=Blend(BackColor,ink,.18f);
            g.DrawLine(pen,Physical(37,y+14),Physical(w-37,y+14));
            pen.Color=pink?Color.FromArgb(191,93,137):Color.FromArgb(246,195,124);
            if (updateShown>0) g.DrawLine(pen,Physical(37,y+14),Physical(37+(int)((w-74)*updateShown/100),y+14));
            if (updatePercent>=100) OrbitText(g,stage,R(34,y+28,w-68,30),14*ScaleFactor,ink,true);
        }
    }
}
