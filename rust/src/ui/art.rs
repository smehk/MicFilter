//! Pixel art (logo, drapeaux), micro, et images des 6 thèmes (Pixel.cs, Themes.cs, Vertical.cs).

use super::data::*;
use super::gdi::*;
use super::wings::Wings;

pub const THEMES: [(&str, &str); 6] = [
    ("orbit", "Orbit"),
    ("seraphine", "Séraphine Satin"),
    ("vesper-rose", "Vesper Rosé"),
    ("vesper-lame", "Vesper Lame"),
    ("vesper-dechue", "Vesper Déchue"),
    ("seraphine-lame", "Séraphine Lame"),
];
pub const IVORY: Color = rgb(245, 240, 230);
pub const GRAPHITE: Color = rgb(29, 30, 32);

fn round(v: f32) -> i32 {
    (v + 0.5).floor() as i32
}

fn block(g: &Graphics, color: u32, r: Rect, cols: i32, rows: i32, x: f32, y: f32, w: i32, h: i32) {
    let left = round(r.w as f32 * x / cols as f32);
    let top = round(r.h as f32 * y / rows as f32);
    let width = round(r.w as f32 * (x + w as f32) / cols as f32) - left;
    let height = round(r.h as f32 * (y + h as f32) / rows as f32) - top;
    if width > 0 && height > 0 {
        g.fill_rect((r.x + left) as f32, (r.y + top) as f32, width as f32, height as f32, 0xff00_0000 | color);
    }
}

/// L'œil sur pied. `x`, `y` : direction du regard.
pub fn logo(g: &Graphics, mut r: Rect, x: f32, y: f32) {
    let state = g.save();
    g.antialias(false);
    if r.h == 16 && x == 0.0 && y == 0.0 {
        // Correction optique à la taille de la zone de notification.
        for (row, line) in TRAY.iter().enumerate() {
            for (col, c) in line.chars().enumerate() {
                if c != '.' {
                    let ink = match c {
                        '#' => 0,
                        '=' => 4,
                        _ => 2,
                    };
                    block(g, INK[ink], r, 12, 16, col as f32, row as f32, 1, 1);
                }
            }
        }
        g.restore(state);
        return;
    }
    // Seuls la pupille et son reflet bougent.
    let pupil_x = (x * 2.5 * r.w as f32 / 32.0).round_ties_even() as i32;
    let pupil_y = (y * 1.15 * r.h as f32 / 40.0).round_ties_even() as i32;
    for (i, layer) in LAYERS.iter().enumerate() {
        if i == 9 {
            r.x += pupil_x;
            r.y += pupil_y;
        }
        if r.h < 40 && i == 10 {
            continue;
        }
        if r.h <= 24 && matches!(i, 3..=7 | 10) {
            continue;
        }
        for d in layer.chunks_exact(4) {
            block(g, INK[i], r, 32, 40, d[0] as f32, d[1] as f32, d[2] as i32, d[3] as i32);
        }
    }
    g.restore(state);
}

fn flag_color(code: &str, x: i32, y: i32) -> u32 {
    const WHITE: u32 = 0xfffaf1;
    const RED: u32 = 0xe52c43;
    const BLUE: u32 = 0x214894;
    const YELLOW: u32 = 0xffcb2c;
    let (mut a, b) = (x as f64 - 11.5, y as f64 - 7.5);
    let (u, v) = (a.abs(), b.abs());
    let d = (u * 2.0 / 3.0 - v).abs();
    match code {
        "it" => match x {
            0..=7 => 0x03956b,
            8..=15 => WHITE,
            _ => RED,
        },
        "de" => match y {
            0..=4 => 0x101117,
            5..=10 => RED,
            _ => YELLOW,
        },
        "es" => {
            if !(4..=11).contains(&y) {
                RED
            } else if (5..=8).contains(&x) && (6..=9).contains(&y) {
                if x == 7 && y == 8 { WHITE } else { 0xba2831 }
            } else {
                YELLOW
            }
        }
        "en" => {
            if u < 2.0 || v < 2.0 {
                RED
            } else if u < 3.0 || v < 3.0 {
                WHITE
            } else if d < 0.75 {
                RED
            } else if d < 2.0 {
                WHITE
            } else {
                0x193574
            }
        }
        "pt" => {
            if a * a + b * b < 14.0 {
                if (a * 0.3).floor() == (y - 8) as f64 { WHITE } else { BLUE }
            } else if u + 1.6 * v < 11.0 {
                YELLOW
            } else {
                0x00965c
            }
        }
        "tr" => {
            a = x as f64 - 9.0;
            if (a * a + b * b < 30.0 && (a - 2.0) * (a - 2.0) + b * b > 16.0)
                || (x == 16 && v < 2.2)
                || ((x - 16).abs() < 3 && y == 7)
                || ((x - 16).abs() == 1 && y == 9)
            {
                WHITE
            } else {
                0xe31635
            }
        }
        _ => match x {
            0..=7 => BLUE,
            8..=15 => WHITE,
            _ => RED,
        },
    }
}

pub fn flag(g: &Graphics, r: Rect, code: &str) {
    let state = g.save();
    g.antialias(false);
    for y in 0..16 {
        let mut x = 0;
        while x < 24 {
            let color = flag_color(code, x, y);
            let mut end = x + 1;
            while end < 24 && flag_color(code, end, y) == color {
                end += 1;
            }
            block(g, color, r, 24, 16, x as f32, y as f32, end - x, 1);
            x = end;
        }
    }
    g.restore(state);
}

/// Dessiné sur la même grille de 40 unités dans la fenêtre et les menus.
pub fn microphone(g: &Graphics, color: Color) {
    let s = stroke(color, 1.6);
    g.arc(16.0, 11.0, 7.0, 7.0, 180.0, 180.0, s);
    g.arc(16.0, 15.0, 7.0, 7.0, 0.0, 180.0, s);
    g.line(16.0, 14.0, 16.0, 19.0, s);
    g.line(23.0, 14.0, 23.0, 19.0, s);
    g.arc(13.0, 12.0, 13.0, 13.0, 0.0, 180.0, s);
    g.line(19.5, 25.0, 19.5, 28.0, s);
}

macro_rules! png {
    ($name:expr) => {
        include_bytes!(concat!("../../../assets/themes/", $name, ".png"))
    };
}

macro_rules! table {
    ($($name:literal),* $(,)?) => {
        fn asset(name: &str) -> &'static [u8] {
            match name {
                $($name => png!($name),)*
                _ => &[],
            }
        }
    };
}

table!(
    "seraphine-0-96", "seraphine-0", "seraphine-100-96", "seraphine-100", "seraphine-20-96", "seraphine-20",
    "seraphine-40-96", "seraphine-40", "seraphine-60-96", "seraphine-60", "seraphine-80-96", "seraphine-80",
    "seraphine-lace", "seraphine-lame-0", "seraphine-lame-100", "seraphine-lame-20", "seraphine-lame-40",
    "seraphine-lame-60", "seraphine-lame-80", "seraphine-lame-wings", "seraphine-mark", "seraphine-motion-bow",
    "seraphine-motion-dial", "seraphine-motion-fill", "seraphine-motion-halo", "seraphine-motion-wing",
    "vesper-dechue-0", "vesper-dechue-100", "vesper-dechue-20", "vesper-dechue-40", "vesper-dechue-60",
    "vesper-dechue-80", "vesper-dechue-wings", "vesper-lame-0-96", "vesper-lame-0", "vesper-lame-100-96",
    "vesper-lame-100", "vesper-lame-20-96", "vesper-lame-20", "vesper-lame-40-96", "vesper-lame-40",
    "vesper-lame-60-96", "vesper-lame-60", "vesper-lame-80-96", "vesper-lame-80", "vesper-lame-lace",
    "vesper-lame-mark", "vesper-rose-0-96", "vesper-rose-0", "vesper-rose-100-96", "vesper-rose-100",
    "vesper-rose-20-96", "vesper-rose-20", "vesper-rose-40-96", "vesper-rose-40", "vesper-rose-60-96",
    "vesper-rose-60", "vesper-rose-80-96", "vesper-rose-80", "vesper-rose-lace", "vesper-rose-mark",
);

/// Images du thème actif seulement, à la densité de l'écran.
pub struct ThemeArt {
    pub id: &'static str,
    pub background: Color,
    pub mark: Bitmap,
    lace: Bitmap,
    frames: [Option<Bitmap>; 6],
    size: (i32, i32),
    trim: Option<Bitmap>,
    wings: Option<Wings>,
    /// Les mêmes ailes au repos (animations désactivées).
    still: Option<Bitmap>,
    /// Couches animées de Séraphine Satin, dans l'ordre aile, halo, cadran, dentelle, nœud.
    satin: Vec<Bitmap>,
    satin_size: (i32, i32),
}

fn half_round(v: f64) -> i32 {
    v.round_ties_even() as i32
}

impl ThemeArt {
    pub fn new(index: usize) -> Self {
        let id = THEMES[index].0;
        let base = match index {
            4 => "vesper-lame",
            5 => "seraphine",
            _ => id,
        };
        Self {
            id,
            background: if matches!(index, 1 | 5) { rgb(255, 243, 247) } else { rgb(21, 21, 24) },
            mark: Bitmap::png(asset(&format!("{base}-mark"))),
            lace: Bitmap::png(asset(&format!("{base}-lace"))),
            frames: Default::default(),
            size: (0, 0),
            trim: None,
            wings: None,
            still: None,
            satin: Vec::new(),
            satin_size: (0, 0),
        }
    }

    fn load(&self, suffix: &str) -> Bitmap {
        Bitmap::png(asset(&format!("{}-{suffix}", self.id)))
    }

    pub fn trim(&mut self, w: i32, h: i32) -> &Bitmap {
        if !self.trim.as_ref().is_some_and(|t| t.w == w && t.h == h) {
            let next = Bitmap::new(w, h);
            let g = next.graphics();
            g.clear(self.background);
            g.interpolation(7);
            if self.id.starts_with("seraphine") {
                // Les quatre coins ont été exportés avec des marges inégales : un motif en miroir.
                g.half_pixel();
                let side = half_round(w as f64 * 300.0 / 1360.0);
                for x in [0, w] {
                    for y in [0, h] {
                        let state = g.save();
                        g.translate(x as f32, y as f32);
                        g.scale(if x == 0 { 1.0 } else { -1.0 }, if y == 0 { 1.0 } else { -1.0 });
                        g.image_part(&self.lace, Rect::new(0, 0, side, side), Rect::new(11, 11, 300, 300), 1.0);
                        g.restore(state);
                    }
                }
            } else {
                g.image(&self.lace, 0.0, 0.0, w as f32, h as f32);
            }
            drop(g);
            self.trim = Some(next);
        }
        self.trim.get_or_insert_with(|| Bitmap::new(w, h))
    }

    fn vertical(&self) -> bool {
        matches!(self.id, "vesper-dechue" | "seraphine-lame")
    }

    fn vertical_layer(&self, suffix: &str, w: i32, h: i32) -> Bitmap {
        let source = self.load(suffix);
        let result = Bitmap::new(w, h);
        let g = result.graphics();
        g.interpolation(6);
        g.half_pixel();
        let top = -half_round(w as f64 * 60.0 / 510.0);
        let height = half_round(w as f64 * 526.0 / 510.0);
        g.image(&source, 0.0, top as f32, w as f32, height as f32);
        drop(g);
        result
    }

    /// Image fixe du cadran pour `percent` (multiple de 20), de la taille du contrôle.
    pub fn frame(&mut self, percent: i32, w: i32, h: i32) -> &Bitmap {
        if self.size != (w, h) {
            self.frames = Default::default();
            self.size = (w, h);
        }
        let index = (percent / 20).clamp(0, 5) as usize;
        if self.frames[index].is_none() {
            let built = self.build_frame(percent, w, h);
            self.frames[index] = Some(built);
        }
        self.frames[index].get_or_insert_with(|| Bitmap::new(w, h))
    }

    fn build_frame(&mut self, percent: i32, w: i32, h: i32) -> Bitmap {
        if self.vertical() {
            return self.vertical_layer(&percent.to_string(), w, h);
        }
        // Rendus 96 ppp sans perte : pas de mise à l'échelle au premier clic.
        if (w, h) == (510, 238) {
            return self.load(&format!("{percent}-96"));
        }
        let source = self.load(&percent.to_string());
        let next = Bitmap::new(w, h);
        let g = next.graphics();
        g.clear(self.background);
        g.scale(w as f32 / 680.0, h as f32 / (238.0 / 0.75));
        g.translate(0.0, -80.0);
        g.interpolation(6);
        g.half_pixel();
        if self.id == "seraphine" {
            let state = g.save();
            g.reset();
            let top = half_round(60.0 * w as f64 / 510.0);
            let height = half_round(378.0 * w as f64 / 510.0);
            let trim = self.trim(w, height);
            g.image_unscaled(trim, 0, -top);
            g.restore(state);
        } else {
            g.image(&self.lace, 0.0, 0.0, 680.0, 504.0);
        }
        g.image(&source, 0.0, 0.0, 680.0, 504.0);
        drop(g);
        next
    }

    /// Thèmes en hauteur : ailes qui respirent et lame qui se couvre.
    #[allow(clippy::too_many_arguments)]
    pub fn portrait(&mut self, g: &Graphics, ox: i32, oy: i32, w: i32, h: i32, value: f64, moving: Option<f64>, lean: f64) {
        let stop = 20 * (value / 20.0).floor() as i32;
        if !self.wings.as_ref().is_some_and(|b| b.size() == (w, h)) {
            let layer = self.vertical_layer("wings", w, h);
            self.wings = Some(Wings::new(&layer, self.id == "seraphine-lame"));
            self.still = Some(layer);
        }
        let top = -half_round(w as f64 * 60.0 / 510.0);
        let height = half_round(w as f64 * 526.0 / 510.0);
        g.image_unscaled(self.trim(w, height), ox, oy + top);
        match (moving, &mut self.wings, &self.still) {
            (Some(time), Some(wings), _) => g.image_unscaled(wings.frame(time, lean), ox, oy),
            (None, _, Some(still)) => g.image_unscaled(still, ox, oy),
            _ => {}
        }
        g.image_unscaled(self.frame(stop, w, h), ox, oy);
        if value <= stop as f64 || stop >= 100 {
            return;
        }
        // Fondu entre deux dépôts voisins, sans combler les trous du film.
        let from = Rect::new(w * 2 / 5, h * 2 / 5, w / 5, h * 3 / 5);
        let to = Rect::new(ox + from.x, oy + from.y, from.w, from.h);
        let next = self.frame(stop + 20, w, h);
        g.image_part(next, to, from, (value - stop as f64) as f32 / 20.0);
    }

    /// Les cinq couches mobiles de Séraphine Satin.
    pub fn satin(&mut self, w: i32, h: i32) -> &[Bitmap] {
        if self.satin_size != (w, h) || self.satin.is_empty() {
            let scale = (w as f64 / 1360.0).min(1.0);
            self.satin = ["wing", "halo", "dial", "fill", "bow"]
                .iter()
                .map(|name| {
                    let original = Bitmap::png(asset(&format!("seraphine-motion-{name}")));
                    let layer = Bitmap::new(
                        half_round(original.w as f64 * scale).max(1),
                        half_round(original.h as f64 * scale).max(1),
                    );
                    let g = layer.graphics();
                    g.interpolation(7);
                    g.half_pixel();
                    g.image(&original, 0.0, 0.0, layer.w as f32, layer.h as f32);
                    drop(g);
                    layer
                })
                .collect();
            self.satin_size = (w, h);
        }
        &self.satin
    }
}
