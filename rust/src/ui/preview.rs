//! Rendu sans fenêtre : aperçus de l'installateur et comparaison avec l'original.

use super::art::THEMES;
use super::data::LABELS;
use super::gdi::*;
use super::panel::Panel;
use super::system::Language;
use crate::engine::Status;
use std::ffi::c_void;
use std::io::Write;
use std::path::Path;
use windows::Win32::Graphics::Gdi::*;

/// Dessine dans une image en mémoire et l'enregistre en BMP 24 bits.
pub fn save(path: &Path, w: i32, h: i32, draw: impl FnOnce(&Graphics)) -> std::io::Result<()> {
    let stride = ((w * 3 + 3) & !3) as usize;
    let mut pixels = vec![0u8; stride * h as usize];
    let failed = || std::io::Error::other("image impossible");
    // SAFETY: section DIB de w x h, copiée avant d'être détruite.
    unsafe {
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: h,
                biPlanes: 1,
                biBitCount: 24,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0).map_err(|_| failed())?;
        let old = SelectObject(dc, bitmap);
        draw(&Graphics::from_hdc(dc));
        let _ = GdiFlush();
        std::ptr::copy_nonoverlapping(bits as *const u8, pixels.as_mut_ptr(), pixels.len());
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(dc);
    }
    let mut file = std::fs::File::create(path)?;
    let total = 54 + pixels.len() as u32;
    let mut header = Vec::with_capacity(54);
    header.extend_from_slice(b"BM");
    for value in [total, 0, 54, 40, w as u32, h as u32] {
        header.extend_from_slice(&value.to_le_bytes());
    }
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&24u16.to_le_bytes());
    for value in [0, pixels.len() as u32, 2835, 2835, 0, 0] {
        header.extend_from_slice(&value.to_le_bytes());
    }
    file.write_all(&header)?;
    file.write_all(&pixels)
}

pub fn sample(language: Language, skin: usize) -> Panel {
    let mut panel = Panel::new(language, 80);
    panel.set_skin(skin);
    panel.status = Status::Active;
    panel.mic = format!("{} (USB)", language.text(29));
    panel
}

fn shot(path: &Path, panel: &mut Panel) -> std::io::Result<()> {
    let (w, h) = panel.size();
    save(path, w, h, |g| panel.paint(g))
}

/// Les mêmes fichiers `skin-*.bmp` que `--preview` en C#.
pub fn skins(folder: &Path) -> std::io::Result<()> {
    let _gdi = Gdiplus::start();
    for (skin, (id, _)) in THEMES.iter().enumerate() {
        for (i, (code, _)) in LABELS.iter().enumerate() {
            let name = match (skin, *code) {
                (0, "fr") => "default".to_string(),
                (0, code) => code.to_string(),
                (_, "fr") => id.to_string(),
                (_, code) => format!("{id}-{code}"),
            };
            shot(&folder.join(format!("skin-{name}.bmp")), &mut sample(Language(i), skin))?;
        }
    }
    Ok(())
}
