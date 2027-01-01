//! Ailes vivantes des thèmes en hauteur : l'image unique est déformée point par point.
//! Chaque aile pivote à l'épaule, le battement gagne la pointe avec un retard, chaque plume
//! frémit à son rythme et l'auréole flotte à part. Coordonnées de l'image d'origine (1300 x 1340).

use super::gdi::Bitmap;

const BREATH: f32 = 6.8;
const FLAP: f32 = 3.6;
const REACH: f32 = 560.0;
/// Pas de la grille de déplacement, en pixels écran.
const CELL: usize = 4;

pub struct Wings {
    source: Vec<u32>,
    frame: Bitmap,
    pixels: Vec<u32>,
    /// Épaule de l'aile gauche ; la droite est son miroir.
    pivot: (f32, f32),
    halo: bool,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lerp(a: u32, b: u32, t: u32) -> u32 {
    // Deux canaux à la fois, poids sur 256.
    let low = ((a & 0x00ff_00ff) * (256 - t) + (b & 0x00ff_00ff) * t) >> 8;
    let high = ((a >> 8) & 0x00ff_00ff) * (256 - t) + ((b >> 8) & 0x00ff_00ff) * t;
    (low & 0x00ff_00ff) | (high & 0xff00_ff00)
}

impl Wings {
    pub fn new(layer: &Bitmap, halo: bool) -> Self {
        let source = layer.read();
        Self {
            pixels: vec![0; source.len()],
            source,
            frame: Bitmap::new(layer.w, layer.h),
            pivot: if halo { (625.0, 480.0) } else { (622.0, 535.0) },
            halo,
        }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.frame.w, self.frame.h)
    }

    /// Point de l'image d'origine à montrer en `(x, y)` à l'instant `time`.
    fn origin(&self, x: f32, y: f32, time: f32, lean: f32) -> (f32, f32) {
        let breath = |at: f32| 0.5 - 0.5 * (at / BREATH * std::f32::consts::TAU).cos();
        if self.halo && y < 295.0 && (500.0..800.0).contains(&x) {
            let lift = -9.0 * breath(time - 0.35);
            let tilt = (time / BREATH * std::f32::consts::TAU).sin() * 0.022;
            let (dx, dy) = (x - 650.0, y - 230.0 - lift);
            let (s, c) = (-tilt).sin_cos();
            return (650.0 + dx * c - dy * s, 230.0 + dx * s + dy * c);
        }
        let right = x > 650.0;
        let mx = if right { 1300.0 - x } else { x };
        let (dx, dy) = (mx - self.pivot.0, y - self.pivot.1);
        let radius = dx.hypot(dy);
        let reach = radius / REACH;
        // L'épaule et le milieu restent fixes : pas de couture entre les deux ailes.
        let free = smooth((radius - 40.0) / 300.0) * smooth((650.0 - mx) / 90.0);
        // Angle de la plume autour de l'épaule : deux voisines ne sont pas en phase.
        let feather = dy.atan2(-dx);
        let side = if right { 0.9 } else { 0.0 };
        let delayed = time - 0.75 * reach.min(1.2);
        let flap = FLAP * breath(delayed) + lean * 2.4 * reach.min(1.0);
        let flutter = reach.min(1.0).powi(2)
            * (1.15 * (time * 2.1 + feather * 13.0 + side).sin() + 0.55 * (time * 3.4 - feather * 23.0 + side * 2.0).sin());
        let angle = (flap * free + flutter * free).to_radians();
        let (s, c) = (-angle).sin_cos();
        let (u, v) = (self.pivot.0 + dx * c - dy * s, self.pivot.1 + dx * s + dy * c);
        (if right { 1300.0 - u } else { u }, v)
    }

    pub fn frame(&mut self, time: f64, lean: f64) -> &Bitmap {
        let (w, h) = (self.frame.w as usize, self.frame.h as usize);
        // Même placement que l'image fixe : 60 unités au-dessus du cadran, sur 510 de large.
        let scale = w as f32 / 1300.0;
        let top = (w as f32 * 60.0 / 510.0).round_ties_even();
        let time = (time % (BREATH as f64 * 1000.0)) as f32;
        let (cols, rows) = (w / CELL + 2, h / CELL + 2);
        let mut grid = Vec::with_capacity(cols * rows);
        for j in 0..rows {
            for i in 0..cols {
                let (x, y) = ((i * CELL) as f32, (j * CELL) as f32);
                let (u, v) = self.origin(x / scale, (y + top) / scale, time, lean as f32);
                grid.push((u * scale - x, v * scale - top - y));
            }
        }
        let at = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                0
            } else {
                self.source[y as usize * w + x as usize]
            }
        };
        for (y, line) in self.pixels.chunks_exact_mut(w).enumerate() {
            let (j, fy) = (y / CELL, (y % CELL) as f32 / CELL as f32);
            for (x, pixel) in line.iter_mut().enumerate() {
                let (i, fx) = (x / CELL, (x % CELL) as f32 / CELL as f32);
                let n = j * cols + i;
                let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let (a, b, c, d) = (grid[n], grid[n + 1], grid[n + cols], grid[n + cols + 1]);
                let sx = x as f32 + mix(mix(a.0, b.0, fx), mix(c.0, d.0, fx), fy);
                let sy = y as f32 + mix(mix(a.1, b.1, fx), mix(c.1, d.1, fx), fy);
                let (left, up) = (sx.floor(), sy.floor());
                let (tx, ty) = (((sx - left) * 256.0) as u32, ((sy - up) * 256.0) as u32);
                let (left, up) = (left as i32, up as i32);
                let upper = lerp(at(left, up), at(left + 1, up), tx);
                let lower = lerp(at(left, up + 1), at(left + 1, up + 1), tx);
                *pixel = lerp(upper, lower, ty);
            }
        }
        self.frame.write(&self.pixels);
        &self.frame
    }
}
