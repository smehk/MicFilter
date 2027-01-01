//! La fenêtre : état, disposition et dessin (Panel.cs, OrbitDial.cs, *Motion.cs, Vertical.cs,
//! UpdateWindow.cs et le dessin de ListenWindow.cs). Aucune logique Windows ici.

use super::art::{self, ThemeArt, GRAPHITE, IVORY, THEMES};
use super::data::GEAR;
use super::gdi::*;
use super::system::Language;
use crate::dsp;
use crate::engine::Status;
use windows::Win32::Graphics::Gdi::{DT_CENTER, DT_END_ELLIPSIS, DT_NOCLIP, DT_RIGHT, DT_VCENTER, DRAW_TEXT_FORMAT};

const VERTICAL_TOP: f32 = 60.0 * 650.0 / 510.0;
const VERTICAL_HEIGHT: f32 = 386.0 * 650.0 / 510.0;
/// Les images sont rendues en 680 x 504, deux fois la grille native.
const SCENE_HEIGHT: f32 = 238.0 / 0.75;
const START: f64 = 143.0;
const SWEEP: f64 = 254.0;

/// Ce qu'un clic désigne.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Hit {
    #[default]
    None,
    Select,
    Gear,
    Close,
    Raw,
    Locale,
    Boot,
    Minimize,
    Appearance,
    Updates,
    Record,
    Before,
    After,
}

#[derive(Default)]
pub struct Slider {
    pub displayed: f64,
    pub origin: f64,
    pub target: i32,
    pub lean: f64,
    pub previous_lean: f64,
    pub seconds: f64,
    pub moving_art: bool,
    pub transmitted: f32,
}

/// Ce que le dessin de l'essai vocal doit montrer.
#[derive(Default, Clone)]
pub struct Voice {
    pub clip: bool,
    pub ready: bool,
    pub seconds: f64,
    pub percent: i32,
    /// 1 = avant, 2 = après.
    pub playing: u8,
    /// Identifiant de texte, 0 = aucun.
    pub error: usize,
}

pub struct Panel {
    pub language: Language,
    pub skin: usize,
    pub art: Option<ThemeArt>,
    pub level: i32,
    pub status: Status,
    /// Vide = aucun micro choisi.
    pub mic: String,
    pub preferences: bool,
    pub startup: bool,
    pub auto_update: bool,
    pub scale: f32,
    pub hover: Hit,
    pub gaze: (f32, f32),
    pub blink: f32,
    pub slide: i32,
    pub raw_amount: f32,
    pub switch_amount: f32,
    pub update_percent: i32,
    pub update_shown: f32,
    pub slider: Slider,
    pub voice: Voice,
}

fn trimmed_mic(mic: &str) -> &str {
    mic.strip_prefix("Microphone (").and_then(|s| s.strip_suffix(')')).unwrap_or(mic)
}

impl Panel {
    pub fn new(language: Language, level: i32) -> Self {
        Self {
            language,
            skin: 0,
            art: None,
            level,
            status: Status::Connecting,
            mic: String::new(),
            preferences: false,
            startup: true,
            auto_update: true,
            scale: 1.0,
            hover: Hit::None,
            gaze: (0.0, 0.0),
            blink: 0.0,
            slide: 0,
            raw_amount: if level == 0 { 1.0 } else { 0.0 },
            switch_amount: 1.0,
            update_percent: -1,
            update_shown: 0.0,
            slider: Slider { displayed: level as f64, origin: level as f64, target: level, ..Slider::default() },
            voice: Voice::default(),
        }
    }

    pub fn set_skin(&mut self, skin: usize) {
        self.skin = skin.min(THEMES.len() - 1);
        self.art = (self.skin != 0).then(|| ThemeArt::new(self.skin));
        self.slider.moving_art = false;
    }

    pub fn t(&self, id: usize) -> &'static str {
        self.language.text(id)
    }

    pub fn state_label(&self) -> &'static str {
        self.t(match self.status {
            Status::Active if self.level == 0 => 14,
            Status::Active => 15,
            Status::MicUnavailable => 30,
            Status::Connecting => 33,
            Status::LocalTest => 36,
            Status::DriverMissing | Status::AudioUnavailable => 38,
        })
    }

    pub fn px(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round_ties_even() as i32
    }
    fn fx(&self, v: i32) -> f32 {
        self.px(v) as f32
    }
    pub fn r(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect::new(self.px(x), self.px(y), self.px(w), self.px(h))
    }
    fn p(&self, x: i32, y: i32) -> (f32, f32) {
        (self.fx(x), self.fx(y))
    }

    fn wide(&self) -> bool {
        self.skin != 0 && !self.preferences
    }
    fn extra(&self) -> i32 {
        if self.skin >= 4 { 148 } else { 0 }
    }
    fn pink(&self) -> bool {
        matches!(self.skin, 1 | 5)
    }

    pub fn size(&self) -> (i32, i32) {
        if self.wide() {
            (self.px(510), self.px(378 + self.extra()))
        } else {
            (self.px(410), self.px(if self.preferences { 358 } else { 275 }))
        }
    }

    fn background(&self) -> Color {
        match &self.art {
            Some(art) if self.wide() => art.background,
            _ => GRAPHITE,
        }
    }

    /// Rectangles logiques (96 ppp).
    fn gear(&self) -> Rect {
        Rect::new(if self.wide() { 376 } else { 276 }, 15, 36, 34)
    }
    fn minimize(&self) -> Rect {
        Rect::new(if self.wide() { 412 } else { 312 }, 15, 36, 34)
    }
    fn close(&self) -> Rect {
        Rect::new(if self.wide() { 448 } else { 348 }, 15, 36, 34)
    }
    pub fn select(&self) -> Rect {
        if self.wide() { Rect::new(40, 306 + self.extra(), 278, 42) } else { Rect::new(206, 114, 180, 42) }
    }
    fn raw(&self) -> Rect {
        if self.wide() { Rect::new(332, 306 + self.extra(), 138, 42) } else { Rect::new(206, 172, 180, 42) }
    }

    /// Le cadran, en pixels.
    pub fn dial(&self) -> Rect {
        if self.wide() {
            self.r(0, 60, 510, 238 + self.extra())
        } else {
            self.r(14, 74 + self.slide, 180, 168)
        }
    }

    pub fn dial_visible(&self) -> bool {
        !self.preferences && self.update_percent < 0
    }

    /// Les trois boutons de l'essai vocal, en pixels.
    pub fn voice_buttons(&self) -> [Rect; 3] {
        let origin = self.r(24, 244 + self.slide, 360, 102);
        let gap = self.px(8);
        let w = ((origin.w - 2 * gap) / 3).max(1);
        let (y, h) = (origin.y + self.px(41), self.px(38));
        [
            Rect::new(origin.x, y, w, h),
            Rect::new(origin.x + w + gap, y, w, h),
            Rect::new(origin.x + 2 * (w + gap), y, (origin.w - 2 * (w + gap)).max(1), h),
        ]
    }

    pub fn hit(&self, x: i32, y: i32) -> Hit {
        let (lx, mut ly) = ((x as f32 / self.scale) as i32, (y as f32 / self.scale) as i32);
        if self.close().contains(lx, ly) {
            return Hit::Close;
        }
        if self.minimize().contains(lx, ly) {
            return Hit::Minimize;
        }
        if self.update_percent >= 0 {
            return Hit::None;
        }
        if self.gear().contains(lx, ly) {
            return Hit::Gear;
        }
        if self.preferences {
            let enabled = [true, self.voice.ready, self.voice.ready];
            for ((button, hit), on) in
                self.voice_buttons().iter().zip([Hit::Record, Hit::Before, Hit::After]).zip(enabled)
            {
                if on && button.contains(x, y) {
                    return hit;
                }
            }
        }
        ly -= self.slide;
        let inside = |r: Rect| r.contains(lx, ly);
        if self.preferences {
            if inside(Rect::new(196, 163, 188, 37)) {
                Hit::Appearance
            } else if inside(Rect::new(326, 206, 58, 34)) {
                Hit::Updates
            } else if inside(Rect::new(196, 79, 188, 37)) {
                Hit::Locale
            } else if inside(Rect::new(326, 124, 58, 34)) {
                Hit::Boot
            } else {
                Hit::None
            }
        } else if inside(self.select()) {
            Hit::Select
        } else if inside(self.raw()) {
            Hit::Raw
        } else {
            Hit::None
        }
    }

    // ---------- Cadran : souris ----------

    /// Angle depuis le bas à gauche, sens horaire. `None` si trop près ou trop loin du centre.
    pub fn angle_at(&self, x: i32, y: i32, dragging: bool) -> Option<f64> {
        let dial = self.dial();
        let (x, y) = (x - dial.x, y - dial.y);
        if self.skin == 1 {
            let (px, py) = self.logical(x, y, dial);
            let (dx, dy) = (px as f64 - 340.0, py as f64 - 249.0);
            let rr = dx * dx + dy * dy;
            let degrees = (dy.atan2(dx).to_degrees() - 135.0 + 360.0) % 360.0;
            return (rr >= 36.0 * 36.0 && (dragging || rr <= 145.0 * 145.0)).then_some(degrees);
        }
        let x = x as f64 * 180.0 / dial.w.max(1) as f64 - 90.0;
        let y = y as f64 * 168.0 / dial.h.max(1) as f64 - 88.0;
        let degrees = (y.atan2(x).to_degrees() - START + 360.0) % 360.0;
        (x * x + y * y >= 16.0 * 16.0).then_some(degrees)
    }

    fn logical(&self, x: i32, y: i32, dial: Rect) -> (f32, f32) {
        (x as f32 * 680.0 / dial.w.max(1) as f32, 80.0 + y as f32 * SCENE_HEIGHT / dial.h.max(1) as f32)
    }

    /// Thèmes à jauge droite : niveau sous le curseur, `None` hors de la jauge.
    pub fn linear_level(&self, x: i32, y: i32, dragging: bool) -> Option<f64> {
        let dial = self.dial();
        let (x, y) = (x - dial.x, y - dial.y);
        if self.skin >= 4 {
            if !dragging && (x < dial.w / 4 || x > 3 * dial.w / 4) {
                return None;
            }
            let v = VERTICAL_TOP + y as f32 * VERTICAL_HEIGHT / dial.h.max(1) as f32;
            let base = if self.skin == 5 { 527.0 } else { 525.0 };
            return Some((((base - v) / 2.5) as f64).clamp(0.0, 100.0));
        }
        let (px, py) = self.logical(x, y, dial);
        let blade = self.skin == 3;
        let inside = |rx: f32, ry: f32, w: f32, h: f32| px >= rx && px < rx + w && py >= ry && py < ry + h;
        let zone = if blade { inside(32.0, 178.0, 616.0, 190.0) } else { inside(195.0, 95.0, 291.0, 291.0) };
        if !dragging && !zone {
            return None;
        }
        let value = if blade { (630.0 - px as f64) / 3.75 } else { (363.0 - py as f64) / 2.45 };
        Some(value.clamp(0.0, 100.0))
    }

    // ---------- Dessin ----------

    fn label(&self, g: &Graphics, text: &str, r: Rect, px: f32, color: Color, center: bool, bold: bool, geometric: bool) {
        let face = if geometric { "Century Gothic" } else { "Segoe UI" };
        let mut flags: DRAW_TEXT_FORMAT = DT_VCENTER | DT_END_ELLIPSIS;
        if center {
            flags |= DT_CENTER;
        }
        g.text(text, font(face, px * self.scale, bold), r, color, flags);
    }

    pub fn paint(&mut self, g: &Graphics) {
        let (w, h) = self.size();
        g.fill_rect(0.0, 0.0, w as f32, h as f32, self.background());
        g.antialias(true);
        if self.update_percent >= 0 {
            self.paint_update(g, w, h);
            return;
        }
        if self.wide() {
            self.paint_theme(g, w, h);
        } else if self.preferences {
            self.paint_settings(g);
        } else {
            self.paint_home(g);
        }
        if self.dial_visible() {
            self.paint_dial(g);
        }
    }

    fn top_line(&self) -> Stroke {
        stroke(IVORY, 1.5 * self.scale)
    }

    fn lines(&self, g: &Graphics, points: &[(i32, i32)], s: Stroke) {
        let points: Vec<(f32, f32)> = points.iter().map(|&(x, y)| self.p(x, y)).collect();
        g.lines(&points, s);
    }

    fn boxed(&self, g: &Graphics, r: Rect, color: Color, radius: i32) {
        g.round_rect(self.r(r.x, r.y, r.w, r.h), self.fx(radius), color);
    }

    fn paint_header(&self, g: &Graphics) {
        let pen = self.top_line();
        let hot = rgb(62, 63, 65);
        art::logo(g, self.r(24, 15, 28, 35), self.gaze.0, self.gaze.1);
        let title = if self.preferences { self.t(2) } else { "MicFilter" };
        let width = if self.preferences { 210 } else { 111 };
        self.label(g, title, self.r(62, 14, width, 37), 20.0, IVORY, false, true, true);
        if self.hover == Hit::Minimize {
            self.boxed(g, self.minimize(), hot, 9);
        }
        self.lines(g, &[(325, 33), (335, 33)], pen);
        if self.hover == Hit::Close {
            self.boxed(g, self.close(), hot, 9);
        }
        if self.hover == Hit::Gear {
            self.boxed(g, self.gear(), hot, 9);
        }
        self.lines(g, &[(361, 27), (371, 37)], pen);
        self.lines(g, &[(371, 27), (361, 37)], pen);
    }

    fn paint_settings(&self, g: &Graphics) {
        let pen = self.top_line();
        let (fill, hot) = (rgb(49, 50, 52), rgb(62, 63, 65));
        let dim = rgb(105, 105, 105);
        let y = self.slide;
        self.paint_header(g);
        self.lines(g, &[(293, 27), (287, 33), (293, 39)], pen);
        self.lines(g, &[(288, 33), (302, 33)], pen);
        g.line(self.fx(24), self.fx(64), self.fx(384), self.fx(64), Stroke { color: hot, width: 1.0, round: false });

        // Apparence et mises à jour.
        let theme = self.language.pick(["Apparence", "Design", "Apariencia", "Aspetto", "Aparência", "Görünüm", "Appearance"]);
        let update = self.language.pick([
            "Mises à jour automatiques",
            "Automatische Updates",
            "Actualizaciones automáticas",
            "Aggiornamenti automatici",
            "Atualizações automáticas",
            "Otomatik güncellemeler",
            "Automatic updates",
        ]);
        self.label(g, theme, self.r(24, 163 + y, 165, 37), 15.0, IVORY, false, false, true);
        g.round_rect(self.r(196, 163 + y, 188, 37), self.fx(9), if self.hover == Hit::Appearance { hot } else { fill });
        self.label(g, THEMES[self.skin].1, self.r(208, 163 + y, 146, 37), 14.0, IVORY, false, false, false);
        self.lines(g, &[(362, 179 + y), (367, 184 + y), (372, 179 + y)], pen);
        self.label(g, update, self.r(24, 206 + y, 298, 34), 15.0, IVORY, false, false, true);
        g.round_rect(self.r(346, 214 + y, 38, 20), self.fx(20), if self.auto_update { IVORY } else { dim });
        let knob = self.r(if self.auto_update { 367 } else { 349 }, 217 + y, 14, 14);
        g.fill_ellipse(knob.x as f32, knob.y as f32, knob.w as f32, knob.h as f32, if self.auto_update { GRAPHITE } else { IVORY });

        // Langue et démarrage.
        self.label(g, self.t(1), self.r(24, 79 + y, 165, 37), 15.0, IVORY, false, false, true);
        self.boxed(g, Rect::new(196, 79 + y, 188, 37), if self.hover == Hit::Locale { hot } else { fill }, 9);
        art::flag(g, self.r(207, 90 + y, 24, 16), self.language.code());
        self.label(g, self.t(0), self.r(241, 79 + y, 118, 37), 14.0, IVORY, false, false, false);
        self.lines(g, &[(362, 95 + y), (367, 100 + y), (372, 95 + y)], pen);
        self.label(g, self.t(4), self.r(24, 124 + y, 298, 34), 15.0, IVORY, false, false, true);
        let t = self.switch_amount;
        g.round_rect(self.r(346, 132 + y, 38, 20), self.fx(20), blend(dim, IVORY, t));
        let knob = self.r(349 + (18.0 * t).round_ties_even() as i32, 135 + y, 14, 14);
        g.fill_ellipse(knob.x as f32, knob.y as f32, knob.w as f32, knob.h as f32, blend(IVORY, GRAPHITE, t));
        self.paint_voice(g);
    }

    fn paint_voice(&self, g: &Graphics) {
        let origin = self.r(24, 244 + self.slide, 360, 102);
        let d = |v: i32| self.px(v);
        self.label(g, self.t(5), Rect::new(origin.x, origin.y + d(6), d(196), d(26)), 15.0, IVORY, false, true, true);
        let v = &self.voice;
        let info = if v.error != 0 {
            self.t(v.error).to_string()
        } else if v.playing != 0 {
            self.t(if v.playing == 1 { 12 } else { 13 }).to_string()
        } else if v.clip && !v.ready {
            format!("{:.1} / 5 s", v.seconds.min(5.0))
        } else if v.ready {
            format!("{} %", v.percent)
        } else {
            "5 s".into()
        };
        g.text(
            &info,
            font("Segoe UI", d(12) as f32, false),
            Rect::new(origin.x + d(196), origin.y + d(6), (origin.w - d(196)).max(1), d(26)),
            if v.error == 0 { rgb(187, 187, 194) } else { rgb(245, 222, 179) },
            DT_RIGHT | DT_VCENTER | DT_END_ELLIPSIS,
        );
        let texts = [
            self.t(if v.ready { 10 } else if v.clip { 9 } else { 6 }),
            self.t(if v.playing == 1 { 11 } else { 7 }),
            self.t(if v.playing == 2 { 11 } else { 8 }),
        ];
        let enabled = [true, v.ready, v.ready];
        for (i, button) in self.voice_buttons().into_iter().enumerate() {
            let hovered = self.hover == [Hit::Record, Hit::Before, Hit::After][i];
            let back = match (i, hovered) {
                (0, false) => IVORY,
                (0, true) => rgb(255, 252, 244),
                (_, false) => rgb(50, 51, 53),
                (_, true) => rgb(68, 69, 72),
            };
            g.fill_rect(button.x as f32, button.y as f32, button.w as f32, button.h as f32, back);
            let ink = match (i, enabled[i]) {
                (0, _) => GRAPHITE,
                (_, true) => IVORY,
                (_, false) => rgb(130, 130, 130),
            };
            g.text(texts[i], font("Segoe UI", 12.67 * self.scale, false), button, ink, DT_CENTER | DT_VCENTER | DT_END_ELLIPSIS);
        }
    }

    fn paint_home(&self, g: &Graphics) {
        let mut pen = self.top_line();
        let (fill, hot) = (rgb(49, 50, 52), rgb(62, 63, 65));
        let muted = rgb(204, 203, 199);
        let y = self.slide;
        self.paint_header(g);

        let label = self.state_label();
        let small = font("Segoe UI", 12.0 * self.scale, false);
        let length = self.px(84).min(g.text_width(label, small) + 2);
        let dot = if self.status == Status::Active { IVORY } else { rgb(245, 222, 179) };
        g.fill_ellipse((self.px(257) - length) as f32, self.fx(30), self.fx(6), self.fx(6), dot);
        g.text(
            label,
            small,
            Rect::new(self.px(270) - length, self.px(16), length, self.px(33)),
            muted,
            DT_VCENTER | DT_END_ELLIPSIS,
        );

        // Engrenage au pixel.
        let state = g.save();
        g.antialias(false);
        for (row, line) in GEAR.iter().enumerate() {
            let cells: Vec<bool> = line.chars().map(|c| c == '#').collect();
            let mut x = 0;
            while x < cells.len() {
                if !cells[x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < cells.len() && cells[x] {
                    x += 1;
                }
                let gx = self.gear().x + 9;
                let (left, right) = (self.px(gx + start as i32), self.px(gx + x as i32));
                let (top, bottom) = (self.px(23 + row as i32), self.px(24 + row as i32));
                g.fill_rect(left as f32, top as f32, (right - left) as f32, (bottom - top) as f32, IVORY);
            }
        }
        g.restore(state);

        self.label(g, self.t(16), self.r(207, 71 + y, 186, 34), 15.0, muted, false, false, true);
        let select = self.select();
        self.boxed(g, Rect { y: select.y + y, ..select }, if self.hover == Hit::Select { hot } else { fill }, 11);
        pen.color = muted;
        let state = g.save();
        g.translate(self.fx(select.x), self.fx(select.y + 1 + y));
        g.scale(self.scale, self.scale);
        art::microphone(g, IVORY);
        g.restore(state);
        let input = if self.mic.is_empty() { self.t(35) } else { trimmed_mic(&self.mic) };
        self.label(g, input, self.r(239, 114 + y, 117, 42), 14.0, IVORY, false, false, false);
        self.lines(g, &[(363, 133 + y), (368, 138 + y), (373, 133 + y)], pen);
        let raw = self.raw();
        let back = if self.hover == Hit::Raw { hot } else { self.background() };
        self.boxed(g, Rect { y: raw.y + y, ..raw }, blend(back, IVORY, self.raw_amount), 42);
        pen.color = blend(rgb(85, 85, 85), IVORY, self.raw_amount);
        g.path(&Path::rounded(self.r(206, 172 + y, 180, 42), self.fx(42)), pen);
        let ink = blend(IVORY, GRAPHITE, self.raw_amount);
        self.label(g, self.t(14), self.r(206, 172 + y, 180, 42), 14.0, ink, true, false, true);
    }

    fn paint_theme(&mut self, g: &Graphics, w: i32, h: i32) {
        let pink = self.pink();
        let ink = if pink { rgb(104, 46, 73) } else { IVORY };
        let line = if pink { rgb(215, 157, 180) } else { rgb(80, 76, 82) };
        let fill = if pink { rgb(255, 250, 252) } else { rgb(31, 30, 34) };
        let left = if pink { 112 } else { 82 };
        g.interpolation(7);
        let mx = if pink { 51 } else { 27 };
        let mark = self.r(mx, 25, 60, 38);
        if let Some(art) = &mut self.art {
            g.image_unscaled(art.trim(w, h), 0, 0);
            g.image(&art.mark, mark.x as f32, mark.y as f32, mark.w as f32, mark.h as f32);
        }
        // L'œil qui suit le curseur et cligne.
        let s = self.scale;
        let (mut eye_x, mut eye_y) = ((mx as f32 + 29.7) * s, 41.0 * s);
        let lid = (1.0 - self.blink * 0.94) * s;
        g.fill_ellipse(eye_x - 7.5 * s, eye_y - 5.3 * s, 15.0 * s, 10.6 * s, if pink { ink } else { rgb(15, 13, 18) });
        g.fill_ellipse(eye_x - 6.7 * s, eye_y - 4.6 * lid, 13.4 * s, 9.2 * lid, rgb(255, 248, 245));
        let iris = if pink { ink } else { rgb(101, 4, 22) };
        eye_x += self.gaze.0 * 2.8 * s;
        eye_y += self.gaze.1 * lid;
        g.fill_ellipse(eye_x - 3.5 * s, eye_y - 3.5 * lid, 7.0 * s, 7.0 * lid, iris);
        g.fill_ellipse(eye_x + 0.25 * s, eye_y - 2.0 * lid, 1.65 * s, 1.65 * lid, rgb(255, 255, 255));
        g.text("MicFilter", font("Georgia", 22.0 * s, true), self.r(left, 27, 127, 36), ink, DT_VCENTER | DT_NOCLIP);
        self.label(g, self.state_label(), self.r(left + 128, 28, 370 - left - 128, 32), 11.0, ink, false, false, false);
        let p = stroke(ink, 1.45 * s);
        for (rect, id) in [(self.gear(), Hit::Gear), (self.minimize(), Hit::Minimize), (self.close(), Hit::Close)] {
            if self.hover == id {
                let r = self.r(rect.x, rect.y, 34, 34);
                g.fill_ellipse(r.x as f32, r.y as f32, r.w as f32, r.h as f32, alpha(28.0, ink));
            }
        }
        let state = g.save();
        g.translate(self.fx(394), self.fx(32));
        let v = |n: i32| self.fx(n);
        g.ellipse(-v(7), -v(7), v(14), v(14), p);
        g.ellipse(-v(3), -v(3), v(6), v(6), p);
        for _ in 0..8 {
            g.line(0.0, v(7), 0.0, v(9), p);
            g.rotate(45.0);
        }
        g.restore(state);
        self.lines(g, &[(425, 33), (435, 33)], p);
        self.lines(g, &[(461, 27), (471, 37)], p);
        self.lines(g, &[(471, 27), (461, 37)], p);
        let (select, raw) = (self.select(), self.raw());
        let y = select.y + self.slide;
        for (rect, id) in [(select, Hit::Select), (raw, Hit::Raw)] {
            let on = id == Hit::Raw && self.level == 0;
            let area = self.r(rect.x, y, rect.w, rect.h);
            let path = Path::rounded(area, self.fx(if pink { 18 } else { 8 }));
            g.fill_path(&path, if on { ink } else { fill });
            g.path(&path, Stroke { color: if self.hover == id { ink } else { line }, ..p });
        }
        let state = g.save();
        g.translate(self.fx(45), self.fx(y + 1));
        g.scale(s, s);
        art::microphone(g, ink);
        g.restore(state);
        let input = if self.mic.is_empty() { self.t(35) } else { self.mic.as_str() };
        self.label(g, input, self.r(84, y, 197, 42), 14.0, ink, false, false, false);
        self.lines(g, &[(291, y + 19), (296, y + 24), (301, y + 19)], p);
        let raw_ink = if self.level == 0 { fill } else { ink };
        self.label(g, self.t(14), self.r(335, y, 132, 42), 13.0, raw_ink, true, true, false);
    }

    fn paint_dial(&mut self, g: &Graphics) {
        let dial = self.dial();
        let state = g.save();
        g.clip(dial.x as f32, dial.y as f32, dial.w as f32, dial.h as f32);
        if self.wide() {
            match self.skin {
                4 | 5 => self.paint_vertical(g, dial),
                _ => self.paint_scene(g, dial),
            }
        } else {
            self.paint_orbit(g, dial);
        }
        g.restore(state);
    }

    fn polar(percent: f64, radius: f32) -> (f32, f32) {
        let a = (START + SWEEP * percent / 100.0).to_radians();
        (90.0 + radius * a.cos() as f32, 88.0 + radius * a.sin() as f32)
    }

    fn paint_orbit(&self, g: &Graphics, dial: Rect) {
        let quiet = rgb(87, 88, 93);
        g.translate(dial.x as f32, dial.y as f32);
        g.scale(dial.w as f32 / 180.0, dial.h as f32 / 168.0);
        g.antialias(true);
        let shown = self.slider.displayed;
        for i in 0..=50 {
            let major = i % 10 == 0;
            let (a, b) = (Self::polar(i as f64 * 2.0, if major { 65.0 } else { 70.0 }), Self::polar(i as f64 * 2.0, 78.0));
            let color = if shown > 0.0 && (i * 2) as f64 <= shown { IVORY } else { quiet };
            g.line(a.0, a.1, b.0, b.1, stroke(color, if major { 3.0 } else { 2.0 }));
        }
        let r = 57.0;
        g.arc(90.0 - r, 88.0 - r, r * 2.0, r * 2.0, START as f32, SWEEP as f32, stroke(rgb(55, 56, 59), 3.0));
        if self.slider.transmitted > 0.0 {
            let sweep = SWEEP as f32 * self.slider.transmitted;
            g.arc(90.0 - r, 88.0 - r, r * 2.0, r * 2.0, START as f32, sweep, stroke(IVORY, 4.0));
        }
        let p = Self::polar(shown, 72.0);
        g.fill_ellipse(p.0 - 7.0, p.1 - 7.0, 14.0, 14.0, IVORY);
        g.ellipse(p.0 - 7.0, p.1 - 7.0, 14.0, 14.0, stroke(GRAPHITE, 2.0));
        g.text_antialias();
        // Seul le chiffre glisse ; le son utilise tout de suite le niveau choisi.
        let travel = ((self.slider.target as f64 - shown) / 20.0).clamp(-1.0, 1.0) as f32;
        let color = alpha(255.0 - (travel.abs() * 65.0).trunc(), IVORY);
        let text = format!("{} %", shown.round_ties_even() as i32);
        g.string(&text, "Century Gothic", 32.0, true, color, 90.0, 84.0 + travel * 4.0);
    }

    fn paint_scene(&mut self, g: &Graphics, dial: Rect) {
        let satin = self.skin == 1;
        let blade = self.skin == 3;
        let moving = self.slider.moving_art;
        let (ox, oy) = (dial.x, dial.y);
        if !moving || !satin {
            let percent = if moving { 0 } else { self.level };
            if let Some(art) = &mut self.art {
                g.image_unscaled(art.frame(percent, dial.w, dial.h), ox, oy);
            }
        }
        g.translate(ox as f32, oy as f32);
        g.scale(dial.w as f32 / 680.0, dial.h as f32 / SCENE_HEIGHT);
        g.translate(0.0, -80.0);
        g.interpolation(6);
        g.half_pixel();
        g.antialias(true);
        if moving {
            let state = g.save();
            if satin {
                self.paint_satin(g, dial);
            } else {
                self.paint_vesper(g, dial, blade);
            }
            g.restore(state);
        }
        g.text_antialias();
        let text = if satin { rgb(103, 44, 70) } else { rgb(243, 240, 241) };
        let accent = if satin { rgb(181, 73, 112) } else { rgb(255, 192, 208) };
        let heard = self.slider.transmitted;
        let meter = |x: i32, y: i32| {
            for i in -7i32..=7 {
                let a = (heard * 8.0 - i.abs() as f32).clamp(0.0, 1.0);
                let h = 0.45 + a * (11 - i.abs()) as f32 * if i % 2 == 0 { 1.0 } else { 0.68 };
                let color = if a > 0.0 { accent } else { alpha(90.0, text) };
                let cx = (x + 4 * i) as f32;
                g.line(cx, y as f32 - h, cx, y as f32 + h, stroke(color, 2.4));
            }
        };
        if blade {
            meter(234, 144);
            meter(446, 144);
        } else {
            meter(340, if satin { 316 } else { 184 });
        }
        let face = if satin { "Palatino Linotype" } else { "Segoe UI" };
        let value = format!("{}%", self.slider.displayed.round_ties_even() as i32);
        let value_y = if satin { 246.0 } else if blade { 140.0 } else { 230.0 };
        g.string(&value, face, 56.0, !satin, text, 340.0, value_y);
        let title_y = if satin { 293.0 } else if blade { 104.0 } else { 276.0 };
        g.string(self.t(16), face, 16.0, false, text, 340.0, title_y);
        if !blade {
            return;
        }
        for i in 0..=5 {
            let color = if self.level == 20 * i { accent } else { rgb(177, 173, 179) };
            g.string(&(i * 20).to_string(), face, 16.0, false, color, (630 - 75 * i) as f32, 347.0);
        }
    }

    /// Découpe la texture mouillée par la surface libre en mouvement.
    fn wet(&mut self, g: &Graphics, dial: Rect, surface: &Path) {
        let state = g.save();
        g.clip_path(surface);
        g.reset();
        if let Some(art) = &mut self.art {
            g.image_unscaled(art.frame(100, dial.w, dial.h), dial.x, dial.y);
        }
        g.restore(state);
    }

    fn ring(&mut self, g: &Graphics, dial: Rect, time: f32) {
        const CX: f32 = 340.0;
        const CY: f32 = 241.5;
        const OUTER: f32 = 122.0;
        const INNER: f32 = 102.0;
        let f = self.slider.displayed as f32 / 100.0;
        if f <= 0.0 {
            return;
        }
        let ramp = (f.min(1.0 - f) * 16.0).clamp(0.0, 1.0);
        let y = CY + OUTER * (1.0 - 2.0 * f);
        let tilt = ramp * (self.slider.lean as f32 * 17.0 + 1.35 * (2.45 * time).sin());
        let rise = ramp * (3.4 + 0.5 * (3.3 * time).sin());
        let span = |radius: f32, h: f32| (radius * radius - (CY - h) * (CY - h)).max(0.0).sqrt();
        let edge = Path::new();
        for (h, left) in [(y + tilt, true), (y - tilt, false)] {
            let a = CX + if left { -span(OUTER, h) } else { span(INNER, h) };
            let b = CX + if left { -span(INNER, h) } else { span(OUTER, h) };
            let w = (b - a) * 0.19;
            edge.bezier(a, h - rise, a + w, h + 2.0 + tilt * 0.14, b - w, h + 1.0 - tilt * 0.14, b, h - rise);
        }
        let wet = edge.duplicate();
        wet.line(CX + OUTER + 3.0, y - tilt - rise, CX + OUTER + 3.0, CY + OUTER + 4.0);
        wet.line(CX - OUTER - 3.0, CY + OUTER + 4.0, CX - OUTER - 3.0, y + tilt - rise);
        wet.close();
        self.wet(g, dial, &wet);
        let state = g.save();
        let channel = Path::new();
        channel.ellipse(CX - OUTER, CY - OUTER, OUTER * 2.0, OUTER * 2.0);
        channel.ellipse(CX - INNER, CY - INNER, INNER * 2.0, INNER * 2.0);
        g.clip_path(&channel);
        let flat = |color, width| Stroke { color, width, round: false };
        g.path(&edge, flat(alpha((230.0 * ramp).trunc(), rgb(255, 184, 179)), 1.6));
        g.clip_path(&wet);
        let glint = flat(alpha(142.0, rgb(255, 225, 216)), 0.9);
        for i in 0..12 {
            let n = i as f32;
            let a = n * 2.4 + 0.023 * (time * 1.6 + n).sin();
            let r = 110.0 + 5.0 * (n * 3.8 + time * 0.9).sin();
            let size = 1.6 + (i % 3) as f32;
            g.arc(CX + a.cos() * r, CY + a.sin() * r, size, size, 180.0, 117.0, glint);
        }
        g.translate(0.0, 2.0);
        g.path(&edge, glint);
        g.restore(state);
    }

    fn blade(&mut self, g: &Graphics, dial: Rect, time: f32) {
        // Efface le repère zéro avec la partie éteinte de la texture à 100 %.
        let state = g.save();
        g.clip(617.0, 310.0, 26.0, 24.0);
        g.reset();
        if let Some(art) = &mut self.art {
            g.image_unscaled(art.frame(100, dial.w, dial.h), dial.x, dial.y);
        }
        g.restore(state);
        let flat = |color, width| Stroke { color, width, round: false };
        let shown = self.slider.displayed;
        let mut x = 630.0 - 3.75 * shown as f32;
        for i in 0..=5 {
            let xx = (630 - i * 75) as f32;
            g.line(xx, 322.0, xx, 330.0, flat(rgb(102, 100, 105), 1.0));
        }
        g.line(x, 318.0, x, 330.0, flat(alpha(45.0, rgb(255, 185, 217)), 7.0));
        g.line(x, 318.0, x, 330.0, flat(rgb(255, 203, 222), 2.0));
        if shown <= 0.0 {
            return;
        }
        let ripple = self.slider.lean as f32 * 6.0 + 1.8 * (time * 2.3).sin();
        let cap = ((630.0 - x) / 22.0).min(1.0) * ((x - 255.0) / 10.0).min(1.0);
        x += ripple * cap;
        let d = 630.0 - x;
        let profile = |t: f32| if t < 119.0 { 252.0 + 0.43 * t - 0.00142 * t * t } else { 283.0 + 6.0 * ((t - 119.0) * 0.009).sin() };
        let edge = profile(d);
        let wet = Path::new();
        wet.bezier(x + 26.0 * cap, edge - 22.0, x + 18.0 * cap, edge - 13.0, x - 6.0 * cap, edge - 12.0, x, edge + 6.0);
        wet.line(x, edge + 6.0, x, 301.0);
        wet.line(x, 301.0, 638.0, 301.0);
        wet.line(638.0, 301.0, 638.0, 230.0);
        wet.line(638.0, 230.0, x + 26.0 * cap, 230.0);
        wet.close();
        self.wet(g, dial, &wet);
        // Reflets étroits qui suivent le tranchant courbe.
        let coat = g.save();
        g.clip_path(&wet);
        for i in 0..6 {
            let n = i as f32;
            let travel = 28.0 + 60.0 * n + 8.0 * (time * 1.8 + n).sin();
            if travel > d {
                break;
            }
            let h = profile(travel);
            let slope = if travel < 119.0 { 0.43 - 0.00284 * travel } else { 0.054 * ((travel - 119.0) * 0.009).cos() };
            let width = 6.0 + 3.0 * (time * 2.5 + n).sin();
            let mid = h - 4.0 + 0.85 * (time * 3.0 + n).sin();
            let color = alpha((65.0 + 40.0 * (time * 2.0 + n).sin()).trunc(), rgb(255, 203, 204));
            g.line(630.0 - travel - width, mid + slope * width, 630.0 - travel + width, mid - slope * width, flat(color, 0.9));
        }
        g.restore(coat);
        if cap > 0.1 {
            let curve = Path::new();
            curve.bezier(x + 2.0, edge - 1.0, x + 3.0, edge - 5.0, x + 5.0, edge - 6.0, x + 8.0, edge - 7.0);
            g.path(&curve, flat(alpha((150.0 * cap).trunc(), rgb(255, 148, 152)), 1.2));
        }
    }

    fn paint_vesper(&mut self, g: &Graphics, dial: Rect, blade: bool) {
        let seconds = self.slider.seconds;
        let t = (seconds % 1024.0) as f32;
        if blade {
            self.blade(g, dial, t);
        } else {
            self.ring(g, dial, t);
        }
        let phase = (seconds % 6.8) as f32 / 6.8;
        let (dx, dy) = if blade { (630.0, 268.0) } else { (628.0, 335.0) };
        // La goutte reste accrochée ; seul son reflet change avec la lumière.
        let light = alpha((145.0 + 85.0 * (t as f64 * 2.4).sin() as f32).trunc(), rgb(255, 225, 225));
        g.fill_ellipse(dx - 4.4, dy - 1.6 + (t * 2.4).sin(), 1.7, 3.0, light);
        if !(0.2..=0.5).contains(&phase) {
            return;
        }
        let u = (phase - 0.2) / 0.3;
        let x = if blade { 238.0 + u * 390.0 } else { 459.0 + u * 170.0 };
        let strength = (110.0 * (std::f32::consts::PI * u).sin()).trunc();
        let bevel = Path::new();
        if blade {
            bevel.bezier(251.0, 219.0, 403.0, 211.0, 540.0, 217.0, 625.0, 251.0);
            bevel.bezier(625.0, 251.0, 546.0, 226.0, 388.0, 230.0, 251.0, 230.0);
        } else {
            bevel.bezier(472.0, 246.0, 530.0, 262.0, 592.0, 287.0, 624.0, 315.0);
            bevel.bezier(624.0, 315.0, 568.0, 281.0, 522.0, 274.0, 471.0, 264.0);
        }
        bevel.close();
        let tint = |a: f32, r, g, b| alpha(a.trunc(), rgb(r, g, b));
        let stops = [
            (0.0, 0),
            (0.28, 0),
            (0.47, tint(strength, 255, 227, 231)),
            (0.51, tint(strength / 3.0, 255, 245, 248)),
            (0.59, tint(strength / 2.0, 255, 217, 237)),
            (0.85, 0),
            (1.0, 0),
        ];
        g.gradient_path(&bevel, (x - 38.0, 200.0, 76.0, 125.0), 22.0, &stops);
    }

    fn glint(g: &Graphics, x: f32, y: f32, amount: f32) {
        if amount < 0.01 {
            return;
        }
        let beam = Stroke { color: alpha((240.0 * amount).trunc(), rgb(255, 255, 255)), width: 1.3, round: false };
        let r = amount * 6.0;
        g.line(x - r, y, x + r, y, beam);
        g.line(x, y - r, x, y + r, beam);
        g.fill_ellipse(x - r * 0.3, y - r * 0.3, r * 0.6, r * 0.6, rgb(255, 255, 255));
    }

    fn paint_satin(&mut self, g: &Graphics, dial: Rect) {
        let (w, h) = self.size();
        let (seconds, lean, shown) = (self.slider.seconds, self.slider.lean, self.slider.displayed);
        let Some(art) = &mut self.art else { return };
        let saved = g.save();
        g.reset();
        g.image_unscaled(art.trim(w, h), 0, 0);
        g.restore(saved);
        let layers = art.satin(dial.w, dial.h);
        let [wing, halo, face, fill, bow] = layers else { return };
        let saved = g.save();
        g.interpolation(3);
        g.half_pixel();
        g.antialias(true);
        let cycle = seconds / 6.8 % 1.0;
        let phase = cycle * std::f64::consts::TAU;
        let breath = (0.5 - 0.5 * phase.cos()) as f32;
        // Chaque aile pivote à l'épaule, en miroir autour du visage.
        for side in 0..2 {
            let state = g.save();
            if side == 1 {
                g.translate(680.0, 0.0);
                g.scale(-1.0, 1.0);
            }
            g.translate(262.0, 231.0);
            g.rotate(3.4 * breath);
            let flex = phase.sin() as f32 * 0.012;
            g.scale(1.0 + flex, 1.0 - flex);
            g.image(wing, -258.0, -147.0, 320.0, 310.0);
            g.restore(state);
        }
        let ring = g.save();
        g.translate(340.0, 111.0 - 3.0 * breath);
        g.rotate(phase.sin() as f32 * 1.2);
        g.image(halo, -76.0, -25.0, 152.0, 52.0);
        if cycle < 0.48 {
            let arc = std::f64::consts::PI * cycle / 0.48;
            Self::glint(g, (-59.0 * arc.cos()) as f32, (-10.0 * arc.sin()) as f32, arc.sin() as f32);
        }
        g.restore(ring);
        g.image(face, 188.0, 97.0, 304.0, 300.0);
        // La dentelle colorée s'ouvre en suivant l'aiguille.
        let sweep = (shown * 2.7) as f32;
        if sweep > 0.0 {
            let state = g.save();
            let sector = Path::new();
            sector.pie(200.0, 109.0, 280.0, 280.0, 135.0, sweep);
            g.clip_path(&sector);
            g.image(fill, 188.0, 97.0, 304.0, 300.0);
            g.restore(state);
        }
        if cycle > 0.05 && cycle < 0.37 {
            let progress = (cycle - 0.05) / 0.32;
            let arc = (progress - 0.5) * 2.38;
            let glow = (progress * std::f64::consts::PI).sin() as f32;
            let x = (340.0 + 100.0 * arc.sin()) as f32;
            let y = (249.0 - 100.0 * arc.cos()) as f32;
            let reflection = stroke(alpha((204.0 * glow).trunc(), rgb(255, 255, 255)), 2.8);
            g.arc(240.0, 149.0, 200.0, 200.0, arc.to_degrees() as f32 - 99.0, 18.0, reflection);
            Self::glint(g, x, y, glow);
        }
        Self::glint(g, 329.0, 172.0, breath * breath);
        let angle = (sweep as f64 - 135.0).to_radians();
        g.translate(340.0 + (114.15 * angle.sin()) as f32, 249.0 - (114.15 * angle.cos()) as f32);
        g.rotate((lean * 15.0) as f32);
        g.image(bow, -36.0, -31.0, 72.0, 62.0);
        g.restore(saved);
    }

    fn paint_vertical(&mut self, g: &Graphics, dial: Rect) {
        let pink = self.skin == 5;
        let moving = self.slider.moving_art;
        let time = if moving { self.slider.seconds } else { 0.0 };
        let (shown, lean, heard) = (self.slider.displayed, self.slider.lean, self.slider.transmitted);
        if let Some(art) = &mut self.art {
            art.portrait(g, dial.x, dial.y, dial.w, dial.h, shown, moving.then_some(time), lean);
        }
        g.translate(dial.x as f32, dial.y as f32);
        g.scale(dial.w as f32 / 650.0, dial.h as f32 / VERTICAL_HEIGHT);
        g.translate(0.0, -VERTICAL_TOP);
        g.antialias(true);
        g.text_antialias();
        let text = if pink { rgb(103, 44, 70) } else { rgb(242, 235, 239) };
        let accent = if pink { rgb(177, 65, 105) } else { rgb(255, 188, 205) };
        let base = if pink { 527.0 } else { 525.0 };
        let front = base - shown as f32 * 2.5;
        g.line(366.0, front, 379.0, front, stroke(accent, 2.0));
        let marker = [(379.0, front - 6.0), (385.0, front), (379.0, front + 6.0), (373.0, front)];
        g.fill_polygon(&marker, accent);
        let white = Stroke { color: rgb(255, 255, 255), width: 1.0, round: false };
        g.lines(&[marker[0], marker[1], marker[2], marker[3], marker[0]], white);
        if moving && shown > 0.0 {
            // De petits filets descendent les deux biseaux et s'effacent avant la pointe.
            for j in 0..8 {
                let t = (time * (0.18 + j as f64 * 0.016) + j as f64 * 0.618) % 1.0;
                let y = front + (t * t) as f32 * (524.0 - front);
                let side = if j % 2 == 0 { -1.0 } else { 1.0 };
                let x = 325.0 + side * (6 + j * 2) as f32 * ((523.0 - y) / 55.0).clamp(0.0, 1.0);
                let a = (t * std::f64::consts::PI).sin() as f32 * ((524.0 - front) / 80.0).clamp(0.0, 1.0);
                g.fill_ellipse(x - 1.7, y - 5.0, 3.4, 7.0, alpha((a * 204.0).trunc(), rgb(119, 0, 19)));
                g.fill_ellipse(x - 0.9, y - 1.0, 1.1, 2.0, alpha((a * 180.0).trunc(), rgb(255, 225, 222)));
            }
        }
        for i in -13i32..=13 {
            let a = (heard * 14.0 - i.abs() as f32).clamp(0.0, 1.0);
            let h = 1.0 + a * (20 - i.abs()) as f32 * if i % 3 == 0 { 1.0 } else { 0.6 };
            let color = if a > 0.0 { accent } else { alpha(130.0, text) };
            let x = (487 + i * 5) as f32;
            g.line(x, 434.0 - h, x, 434.0 + h, stroke(color, 2.0));
        }
        g.string(&(shown.round_ties_even() as i32).to_string(), "Georgia", 62.0, false, text, 146.0, 432.0);
        g.string("%", "Georgia", 32.0, false, text, if shown >= 99.5 { 219.0 } else { 199.0 }, 432.0);
        g.string(self.t(16), "Segoe UI", 15.0, false, text, 163.0, 490.0);
        let output = self.language.pick([
            "Niveau de sortie",
            "Ausgangspegel",
            "Nivel de salida",
            "Livello di uscita",
            "Nível de saída",
            "Çıkış seviyesi",
            "Output level",
        ]);
        g.string(output, "Segoe UI", 15.0, false, text, 487.0, 490.0);
    }

    fn paint_update(&mut self, g: &Graphics, w: i32, h: i32) {
        let title = self.language.pick([
            "Mise à jour en cours…",
            "Update läuft…",
            "Actualizando…",
            "Aggiornamento in corso…",
            "Atualizando…",
            "Güncelleniyor…",
            "Updating…",
        ]);
        let stage = self.language.pick([
            "Vérification…",
            "Überprüfung…",
            "Verificando…",
            "Verifica…",
            "Verificando…",
            "Doğrulanıyor…",
            "Verifying…",
        ]);
        let themed = self.wide();
        let pink = themed && self.pink();
        let ink = if pink { rgb(101, 45, 70) } else { IVORY };
        let lw = (w as f32 / self.scale) as i32;
        let y = (h as f32 / self.scale / 2.0) as i32 + 12;
        let (mark, logo) = (self.r(23, 20, 60, 38), self.r(24, 15, 28, 35));
        match &mut self.art {
            Some(art) if themed => {
                g.image_unscaled(art.trim(w, h), 0, 0);
                g.image(&art.mark, mark.x as f32, mark.y as f32, mark.w as f32, mark.h as f32);
            }
            _ => art::logo(g, logo, 0.0, 0.0),
        }
        let name = self.r(if themed { 87 } else { 62 }, if themed { 22 } else { 14 }, 180, 37);
        self.label(g, "MicFilter", name, 20.0, ink, false, true, true);
        let pen = stroke(ink, 1.5 * self.scale);
        let x = self.close().x + 18;
        self.lines(g, &[(x - 5, 27), (x + 5, 37)], pen);
        self.lines(g, &[(x + 5, 27), (x - 5, 37)], pen);
        self.lines(g, &[(x - 41, 33), (x - 31, 33)], pen);
        self.label(g, title, self.r(34, y - 40, lw - 148, 36), 17.0, ink, false, true, false);
        let percent = format!("{} %", self.update_percent);
        self.label(g, &percent, self.r(lw - 101, y - 40, 76, 36), 16.0, ink, true, false, false);
        let mut bar = stroke(blend(self.background(), ink, 0.18), self.fx(6));
        g.line(self.fx(37), self.fx(y + 14), self.fx(lw - 37), self.fx(y + 14), bar);
        bar.color = if pink { rgb(191, 93, 137) } else { rgb(246, 195, 124) };
        if self.update_shown > 0.0 {
            let end = 37 + ((lw - 74) as f32 * self.update_shown / 100.0) as i32;
            g.line(self.fx(37), self.fx(y + 14), self.fx(end), self.fx(y + 14), bar);
        }
        if self.update_percent >= 100 {
            self.label(g, stage, self.r(34, y + 28, lw - 68, 30), 14.0, ink, true, false, false);
        }
    }

    /// Le niveau entendu redescend doucement ; rend vrai s'il faut redessiner.
    pub fn read_meter(&mut self, peak: f32, elapsed: f32) -> bool {
        let next = dsp::scale(peak).max(self.slider.transmitted - elapsed * 3.8);
        let changed = next != self.slider.transmitted;
        self.slider.transmitted = next;
        changed
    }
}

