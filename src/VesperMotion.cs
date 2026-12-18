using System;
using System.Drawing;
using System.Drawing.Drawing2D;

partial class Host
{
    sealed partial class Slider
    {
        double seconds, lean;
        bool movingArt;
        internal bool SceneActive => movingArt;
        internal void ClearDecor()
        {
            movingArt=false;
            DisposeSatin();
        }
        public void AnimateScene(double now)
        {
            movingArt = now >= 0 && Skin != 0;
            seconds = movingArt ? now : 0;
            if (!movingArt || motion.Enabled) return;
            if (Skin == 1 || Skin >= 4) Invalidate();
            else if (Skin == 2) Invalidate(new Rectangle(Width/4,0,Width*3/4,Height));
            else Invalidate(new Rectangle(Width/3,Height/3,Width*2/3,Height/2));
        }

        // The two endpoint textures preserve lace, reflections and the original steel.
        // Intersect the wet texture with the moving free surface in design coordinates.
        void Wet(Graphics g, Panel4 panel, GraphicsPath surface)
        {
            var state = g.Save();
            g.SetClip(surface, CombineMode.Intersect);
            g.ResetTransform();
            g.DrawImageUnscaled(panel.art.Frame(100,ClientSize),0,0);
            g.Restore(state);
        }

        void Ring(Graphics g, Panel4 panel, float time)
        {
            const float cx=340, cy=241.5f, outer=122, inner=102;
            float f=(float)displayed/100;
            if (f<=0) return;
            float ramp=Math.Clamp(Math.Min(f,1-f)*16,0,1);
            float y=cy+outer*(1-2*f);
            float tilt=ramp*((float)lean*17+1.35f*MathF.Sin(2.45f*time));
            float rise=ramp*(3.4f+.5f*MathF.Sin(3.3f*time));
            float Span(float radius,float h) => MathF.Sqrt(Math.Max(0,radius*radius-(cy-h)*(cy-h)));
            using var edge = new GraphicsPath();
            void Channel(float h,bool left)
            {
                float a=cx+(left?-Span(outer,h):Span(inner,h));
                float b=cx+(left?-Span(inner,h):Span(outer,h));
                float w=(b-a)*.19f;
                edge.AddBezier(a,h-rise,a+w,h+2+tilt*.14f,b-w,h+1-tilt*.14f,b,h-rise);
            }
            Channel(y+tilt,true);
            Channel(y-tilt,false);
            using var wet=(GraphicsPath)edge.Clone();
            wet.AddLine(cx+outer+3,y-tilt-rise,cx+outer+3,cy+outer+4);
            wet.AddLine(cx-outer-3,cy+outer+4,cx-outer-3,y+tilt-rise);
            wet.CloseFigure();
            Wet(g,panel,wet);
            var state=g.Save();
            using var channel=new GraphicsPath(FillMode.Alternate);
            channel.AddEllipse(cx-outer,cy-outer,outer*2,outer*2);
            channel.AddEllipse(cx-inner,cy-inner,inner*2,inner*2);
            g.SetClip(channel,CombineMode.Intersect);
            using var lip=new Pen(Color.FromArgb((int)(230*ramp),255,184,179),1.6f);
            g.DrawPath(lip,edge);
            g.SetClip(wet,CombineMode.Intersect);
            using var glint=new Pen(Color.FromArgb(142,255,225,216),.9f);
            for(int i=0;i<12;i++)
            {
                float a=i*2.4f+.023f*MathF.Sin(time*1.6f+i);
                float r=110+5*MathF.Sin(i*3.8f+time*.9f);
                float x=cx+MathF.Cos(a)*r, h=cy+MathF.Sin(a)*r;
                g.DrawArc(glint,x,h,1.6f+i%3,1.6f+i%3,180,117);
            }
            g.TranslateTransform(0,2);
            g.DrawPath(glint,edge);
            g.Restore(state);
        }

        void Blade(Graphics g, Panel4 panel, float time)
        {
            // Erase the zero marker with the unlit portion of the full-scale texture.
            var state=g.Save();
            g.SetClip(new RectangleF(617,310,26,24),CombineMode.Intersect);
            g.ResetTransform();
            g.DrawImageUnscaled(panel.art.Frame(100,ClientSize),0,0);
            g.Restore(state);
            float x=630-3.75f*(float)displayed;
            using var tick=new Pen(Color.FromArgb(255,203,222),2);
            for(int i=0;i<=5;i++)
            {
                float xx=630-i*75;
                tick.Color=Color.FromArgb(102,100,105);
                tick.Width=1;
                g.DrawLine(tick,xx,322,xx,330);
            }
            tick.Color=Color.FromArgb(45,255,185,217);
            tick.Width=7;
            g.DrawLine(tick,x,318,x,330);
            tick.Width=2;
            tick.Color=Color.FromArgb(255,203,222);
            g.DrawLine(tick,x,318,x,330);
            if (displayed<=0) return;
            float ripple=(float)lean*6+1.8f*MathF.Sin(time*2.3f);
            float cap=Math.Min(1,(630-x)/22)*Math.Min(1,(x-255)/10);
            x+=ripple*cap;
            float d=630-x;
            float edge=d<119 ? 252+.43f*d-.00142f*d*d : 283+6*MathF.Sin((d-119)*.009f);
            using var wet=new GraphicsPath();
            wet.AddBezier(x+26*cap,edge-22,x+18*cap,edge-13,x-6*cap,edge-12,x,edge+6);
            wet.AddLine(x,edge+6,x,301);
            wet.AddLine(x,301,638,301);
            wet.AddLine(638,301,638,230);
            wet.AddLine(638,230,x+26*cap,230);
            wet.CloseFigure();
            Wet(g,panel,wet);
            // Narrow moving reflections follow the curved lower cutting edge.
            var coat = g.Save();
            g.SetClip(wet,CombineMode.Intersect);
            for (int i=0; i<6; i++)
            {
                float travel=28+60*i+8*MathF.Sin(time*1.8f+i);
                if (travel > d) break;
                float h=travel<119 ? 252+.43f*travel-.00142f*travel*travel : 283+6*MathF.Sin((travel-119)*.009f);
                float slope=travel<119 ? .43f-.00284f*travel : .054f*MathF.Cos((travel-119)*.009f);
                float width=6+3*MathF.Sin(time*2.5f+i);
                float mid=h-4+.85f*MathF.Sin(time*3+i);
                tick.Color=Color.FromArgb((int)(65+40*MathF.Sin(time*2+i)),255,203,204);
                tick.Width=.9f;
                g.DrawLine(tick,630-travel-width,mid+slope*width,630-travel+width,mid-slope*width);
            }
            g.Restore(coat);
            if (cap>.1f)
            {
                tick.Width=1.2f;
                tick.Color=Color.FromArgb((int)(150*cap),255,148,152);
                g.DrawBezier(tick,x+2,edge-1,x+3,edge-5,x+5,edge-6,x+8,edge-7);
            }
        }

        void DrawVesper(Graphics g,Panel4 panel,bool blade)
        {
            float t=(float)(seconds%1024);
            if (blade) Blade(g,panel,t); else Ring(g,panel,t);
            float phase=(float)(seconds%6.8)/6.8f;
            float dx=blade?630:628,dy=blade?268:335;
            // The drop stays attached. Only its highlight changes with the light.
            using var light=new SolidBrush(Color.FromArgb((int)(145+85*Math.Sin(t*2.4)),255,225,225));
            g.FillEllipse(light,dx-4.4f,dy-1.6f+MathF.Sin(t*2.4f),1.7f,3);
            if (phase<.2f || phase>.5f) return;
            float u=(phase-.2f)/.3f;
            float x=blade ? 238+u*390 : 459+u*170;
            int strength=(int)(110*MathF.Sin(MathF.PI*u));
            using var gloss=new LinearGradientBrush(new RectangleF(x-38,200,76,125),Color.Transparent,Color.Transparent,22f);
            gloss.InterpolationColors=new ColorBlend {
                Positions=new[]{0f,.28f,.47f,.51f,.59f,.85f,1f},
                Colors=new[]{Color.Transparent,Color.Transparent,Color.FromArgb(strength,255,227,231),
                    Color.FromArgb(strength/3,255,245,248),Color.FromArgb(strength/2,255,217,237),Color.Transparent,Color.Transparent}};
            using var bevel=new GraphicsPath();
            if (blade)
            {
                bevel.AddBezier(251,219,403,211,540,217,625,251);
                bevel.AddBezier(625,251,546,226,388,230,251,230);
            }
            else
            {
                bevel.AddBezier(472,246,530,262,592,287,624,315);
                bevel.AddBezier(624,315,568,281,522,274,471,264);
            }
            bevel.CloseFigure();
            g.FillPath(gloss,bevel);
        }
    }
}
