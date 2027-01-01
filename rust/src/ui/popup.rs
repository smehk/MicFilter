//! Menus déroulants et menu de la zone de notification (Menus.cs).

use super::art::{self, IVORY};
use super::gdi::*;
use windows::Win32::Graphics::Gdi::{DT_END_ELLIPSIS, DT_VCENTER};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Microphone,
    Open,
    Toggle,
    Quit,
    Headset,
    Language,
    Theme,
    Separator,
}

pub struct Row {
    pub kind: Kind,
    pub text: String,
    pub checked: bool,
    pub enabled: bool,
    /// Code de langue pour les drapeaux.
    pub tag: String,
}

impl Row {
    pub fn new(kind: Kind, text: &str) -> Self {
        Self { kind, text: text.into(), checked: false, enabled: true, tag: String::new() }
    }
    fn height(&self) -> i32 {
        if self.kind == Kind::Separator { 7 } else { 40 }
    }
}

const PADDING: i32 = 5;

pub fn width(rows: &[Row]) -> i32 {
    let kind = rows.first().map(|r| r.kind);
    match kind {
        Some(Kind::Microphone) => 360,
        Some(Kind::Language) => 194,
        _ => 268,
    }
}

pub fn size(rows: &[Row], scale: f32) -> (i32, i32) {
    let h: i32 = rows.iter().map(|r| (r.height() as f32 * scale).round() as i32).sum();
    ((width(rows) as f32 * scale).round() as i32, h + 2 * (PADDING as f32 * scale).round() as i32)
}

/// La ligne sous le curseur.
pub fn row_at(rows: &[Row], scale: f32, y: i32) -> Option<usize> {
    let mut top = (PADDING as f32 * scale).round() as i32;
    for (i, row) in rows.iter().enumerate() {
        let h = (row.height() as f32 * scale).round() as i32;
        if y >= top && y < top + h {
            return (row.kind != Kind::Separator && row.enabled).then_some(i);
        }
        top += h;
    }
    None
}

pub fn paint(g: &Graphics, rows: &[Row], scale: f32, hover: Option<usize>, icon: &Bitmap) {
    let (w, h) = size(rows, scale);
    g.fill_rect(0.0, 0.0, w as f32, h as f32, rgb(33, 33, 35));
    let border = Stroke { color: rgb(65, 65, 67), width: 1.0, round: false };
    for (a, b) in [((0, 0), (w - 1, 0)), ((w - 1, 0), (w - 1, h - 1)), ((w - 1, h - 1), (0, h - 1)), ((0, h - 1), (0, 0))] {
        g.line(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, border);
    }
    let pad = (PADDING as f32 * scale).round() as i32;
    let mut top = pad;
    for (i, row) in rows.iter().enumerate() {
        let height = (row.height() as f32 * scale).round() as i32;
        let state = g.save();
        g.translate(pad as f32, top as f32);
        if row.kind == Kind::Separator {
            let line = Stroke { color: rgb(60, 60, 62), ..border };
            g.line(12.0, 3.0, (w - 2 * pad - 12) as f32, 3.0, line);
        } else {
            paint_row(g, row, w - 2 * pad, height, scale, hover == Some(i), icon, pad, top);
        }
        g.restore(state);
        top += height;
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_row(g: &Graphics, row: &Row, w: i32, h: i32, scale: f32, active: bool, icon: &Bitmap, ox: i32, oy: i32) {
    let s = h as f32 / 40.0;
    let width = (w as f32 / s).round();
    let base = g.save();
    g.scale(s, s);
    g.antialias(true);
    let choice = matches!(row.kind, Kind::Microphone | Kind::Language | Kind::Theme);
    if active || row.checked && choice {
        let shape = Path::new();
        let (right, bottom) = (width - 1.0, 37.0);
        shape.arc(0.0, 1.0, 12.0, 12.0, 180.0, 90.0);
        shape.arc(right - 12.0, 1.0, 12.0, 12.0, 270.0, 90.0);
        shape.arc(right - 12.0, bottom - 12.0, 12.0, 12.0, 0.0, 90.0);
        shape.arc(0.0, bottom - 12.0, 12.0, 12.0, 90.0, 90.0);
        shape.close();
        g.fill_path(&shape, if active { rgb(56, 56, 58) } else { rgb(44, 44, 46) });
    }
    let color = if row.enabled { IVORY } else { rgb(160, 160, 162) };
    let pen = stroke(color, 1.6);
    let face = if row.checked && row.kind == Kind::Microphone { "Segoe UI Semibold" } else { "Segoe UI" };
    let px = |v: f32| (v * scale) as i32;
    g.text(
        &row.text,
        font(face, 14.0 * scale, false),
        Rect::new(ox + px(39.0), oy, w - px(80.0), h),
        color,
        DT_VCENTER | DT_END_ELLIPSIS,
    );
    let check = |g: &Graphics| g.lines(&[(width - 28.0, 20.0), (width - 24.0, 24.0), (width - 16.0, 15.0)], pen);
    match row.kind {
        Kind::Language => {
            let state = g.save();
            g.scale(1.0 / s, 1.0 / s);
            art::flag(g, Rect::new(px(7.0), px(12.0), px(24.0), px(16.0)), &row.tag);
            g.restore(state);
            if row.checked {
                check(g);
            }
        }
        Kind::Microphone => {
            art::microphone(g, color);
            if row.checked {
                check(g);
            }
        }
        Kind::Theme => {
            g.ellipse(12.0, 12.0, 16.0, 16.0, pen);
            if row.checked {
                g.fill_ellipse(16.0, 16.0, 8.0, 8.0, rgb(255, 255, 255));
            }
        }
        Kind::Headset => {
            g.arc(11.0, 12.0, 17.0, 17.0, 180.0, 180.0, pen);
            for x in [11.0, 24.0] {
                g.lines(&[(x, 20.0), (x + 4.0, 20.0), (x + 4.0, 27.0), (x, 27.0), (x, 20.0)], pen);
            }
        }
        Kind::Open => g.image(icon, 8.0, 8.0, 24.0, 24.0),
        Kind::Toggle => {
            for i in 0..4 {
                g.fill_rect((13 + i % 2 * 8) as f32, (13 + i / 2 * 8) as f32, 6.0, 6.0, color);
            }
            let track = stroke(if row.checked { IVORY } else { rgb(105, 105, 105) }, 15.0);
            g.line(width - 32.0, 20.0, width - 18.0, 20.0, track);
            let knob = if row.checked { rgb(0, 0, 0) } else { rgb(255, 255, 255) };
            g.fill_ellipse(if row.checked { width - 23.0 } else { width - 37.0 }, 15.0, 10.0, 10.0, knob);
        }
        Kind::Quit => {
            g.arc(13.0, 13.0, 14.0, 14.0, -54.0, 288.0, pen);
            g.line(20.0, 10.0, 20.0, 19.0, pen);
        }
        Kind::Separator => {}
    }
    g.restore(base);
}
