//! Petite couche sur GDI+ (formes) et GDI (texte), comme System.Drawing et TextRenderer.

use std::ptr::null_mut;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::UI::Shell::SHCreateMemStream;

/// Couleur 0xAARRGGBB.
pub type Color = u32;

pub const fn rgb(r: u32, g: u32, b: u32) -> Color {
    0xff00_0000 | r << 16 | g << 8 | b
}

pub fn alpha(a: f32, color: Color) -> Color {
    (a.clamp(0.0, 255.0) as u32) << 24 | color & 0x00ff_ffff
}

pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let channel = |shift: u32| {
        let (x, y) = ((a >> shift & 255) as f32, (b >> shift & 255) as f32);
        ((x + (y - x) * t).round() as u32) << shift
    };
    0xff00_0000 | channel(16) | channel(8) | channel(0)
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn win(&self) -> RECT {
        RECT { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// À garder tant que GDI+ sert.
pub struct Gdiplus(usize);

impl Gdiplus {
    pub fn start() -> Self {
        let mut token = 0;
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        // SAFETY: structures initialisées ; arrêt dans drop().
        unsafe {
            GdiplusStartup(&mut token, &input, null_mut());
        }
        Self(token)
    }
}

impl Drop for Gdiplus {
    fn drop(&mut self) {
        // SAFETY: jeton rendu par GdiplusStartup.
        unsafe { GdiplusShutdown(self.0) };
    }
}

/// Image 32 bits à alpha prémultiplié.
pub struct Bitmap {
    raw: *mut GpBitmap,
    pub w: i32,
    pub h: i32,
}

const PARGB: i32 = 0x000E_200B;

impl Bitmap {
    pub fn new(w: i32, h: i32) -> Self {
        let mut raw = null_mut();
        // SAFETY: GDI+ alloue les pixels ; libérés dans drop().
        unsafe { GdipCreateBitmapFromScan0(w.max(1), h.max(1), 0, PARGB, None, &mut raw) };
        Self { raw, w: w.max(1), h: h.max(1) }
    }

    pub fn png(data: &[u8]) -> Self {
        let mut loaded = null_mut();
        let (mut w, mut h) = (0u32, 0u32);
        // SAFETY: le flux copie les octets ; l'image source est recopiée puis libérée
        // avant que le flux ne soit relâché.
        unsafe {
            let stream = SHCreateMemStream(Some(data));
            if let Some(stream) = &stream {
                GdipCreateBitmapFromStream(stream, &mut loaded);
            }
            let image = loaded as *mut GpImage;
            GdipGetImageWidth(image, &mut w);
            GdipGetImageHeight(image, &mut h);
            let mut raw = null_mut();
            GdipCloneBitmapAreaI(0, 0, w as i32, h as i32, PARGB, loaded, &mut raw);
            GdipDisposeImage(image);
            Self { raw, w: w as i32, h: h as i32 }
        }
    }

    pub fn graphics(&self) -> Graphics {
        let mut raw = null_mut();
        // SAFETY: le dessin ne survit pas à l'image dans nos usages.
        unsafe { GdipGetImageGraphicsContext(self.raw as *mut GpImage, &mut raw) };
        Graphics { raw }
    }

    /// Les pixels ARGB prémultipliés, ligne par ligne.
    pub fn read(&self) -> Vec<u32> {
        let mut out = vec![0u32; (self.w.max(1) * self.h.max(1)) as usize];
        self.lock(1, |line, row| {
            // SAFETY: `row` pointe sur w pixels.
            unsafe { std::ptr::copy_nonoverlapping(row, out[line * self.w as usize..].as_mut_ptr(), self.w as usize) }
        });
        out
    }

    pub fn write(&mut self, pixels: &[u32]) {
        if pixels.len() < (self.w * self.h) as usize {
            return;
        }
        self.lock(2, |line, row| {
            // SAFETY: `row` pointe sur w pixels ; longueur de la source vérifiée.
            unsafe { std::ptr::copy_nonoverlapping(pixels[line * self.w as usize..].as_ptr(), row, self.w as usize) }
        });
    }

    fn lock(&self, mode: u32, mut each: impl FnMut(usize, *mut u32)) {
        let area = Rect::new(0, 0, self.w, self.h);
        let area = windows::Win32::Graphics::GdiPlus::Rect { X: area.x, Y: area.y, Width: area.w, Height: area.h };
        let mut data = BitmapData::default();
        // SAFETY: verrou rendu avant le retour ; `Scan0` et `Stride` viennent de GDI+.
        unsafe {
            if GdipBitmapLockBits(self.raw, &area, mode, PARGB, &mut data).0 != 0 {
                return;
            }
            for line in 0..self.h as usize {
                each(line, (data.Scan0 as *mut u8).offset(line as isize * data.Stride as isize) as *mut u32);
            }
            GdipBitmapUnlockBits(self.raw, &mut data);
        }
    }

    pub fn icon(&self) -> windows::Win32::UI::WindowsAndMessaging::HICON {
        let mut icon = Default::default();
        // SAFETY: image valide ; l'icône est à détruire par l'appelant.
        unsafe { GdipCreateHICONFromBitmap(self.raw, &mut icon) };
        icon
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: image créée par cette structure.
        unsafe { GdipDisposeImage(self.raw as *mut GpImage) };
    }
}

pub struct Path(*mut GpPath);

impl Path {
    pub fn new() -> Self {
        let mut raw = null_mut();
        // SAFETY: libéré dans drop().
        unsafe { GdipCreatePath(FillModeAlternate, &mut raw) };
        Self(raw)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn bezier(&self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, x4: f32, y4: f32) {
        // SAFETY: chemin valide.
        unsafe { GdipAddPathBezier(self.0, x1, y1, x2, y2, x3, y3, x4, y4) };
    }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        // SAFETY: chemin valide.
        unsafe { GdipAddPathLine(self.0, x1, y1, x2, y2) };
    }
    pub fn arc(&self, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) {
        // SAFETY: chemin valide.
        unsafe { GdipAddPathArc(self.0, x, y, w, h, start, sweep) };
    }
    pub fn ellipse(&self, x: f32, y: f32, w: f32, h: f32) {
        // SAFETY: chemin valide.
        unsafe { GdipAddPathEllipse(self.0, x, y, w, h) };
    }
    pub fn pie(&self, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) {
        // SAFETY: chemin valide.
        unsafe { GdipAddPathPie(self.0, x, y, w, h, start, sweep) };
    }
    pub fn close(&self) {
        // SAFETY: chemin valide.
        unsafe { GdipClosePathFigure(self.0) };
    }
    pub fn duplicate(&self) -> Path {
        let mut raw = null_mut();
        // SAFETY: copie indépendante, libérée dans drop().
        unsafe { GdipClonePath(self.0, &mut raw) };
        Path(raw)
    }
    /// Rectangle à coins arrondis ; `d` est le diamètre des coins.
    pub fn rounded(r: Rect, d: f32) -> Path {
        let p = Path::new();
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
        let d = d.min(w).min(h).max(0.1);
        p.arc(x, y, d, d, 180.0, 90.0);
        p.arc(x + w - d, y, d, d, 270.0, 90.0);
        p.arc(x + w - d, y + h - d, d, d, 0.0, 90.0);
        p.arc(x, y + h - d, d, d, 90.0, 90.0);
        p.close();
        p
    }
}

impl Drop for Path {
    fn drop(&mut self) {
        // SAFETY: chemin créé par cette structure.
        unsafe { GdipDeletePath(self.0) };
    }
}

pub struct Graphics {
    raw: *mut GpGraphics,
}

impl Drop for Graphics {
    fn drop(&mut self) {
        // SAFETY: contexte créé par cette structure.
        unsafe { GdipDeleteGraphics(self.raw) };
    }
}

/// Trait à bouts ronds.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub color: Color,
    pub width: f32,
    pub round: bool,
}

pub const fn stroke(color: Color, width: f32) -> Stroke {
    Stroke { color, width, round: true }
}

impl Graphics {
    pub fn from_hdc(hdc: HDC) -> Self {
        let mut raw = null_mut();
        // SAFETY: le contexte Windows vit plus longtemps que ce dessin.
        unsafe { GdipCreateFromHDC(hdc, &mut raw) };
        Self { raw }
    }

    fn brush(&self, color: Color, draw: impl FnOnce(*mut GpBrush)) {
        let mut brush = null_mut();
        // SAFETY: pinceau créé puis détruit autour du dessin.
        unsafe {
            GdipCreateSolidFill(color, &mut brush);
            draw(brush as *mut GpBrush);
            GdipDeleteBrush(brush as *mut GpBrush);
        }
    }

    fn pen(&self, s: Stroke, draw: impl FnOnce(*mut GpPen)) {
        let mut pen = null_mut();
        // SAFETY: plume créée puis détruite autour du dessin.
        unsafe {
            GdipCreatePen1(s.color, s.width, UnitWorld, &mut pen);
            if s.round {
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
                GdipSetPenLineJoin(pen, LineJoinRound);
            }
            draw(pen);
            GdipDeletePen(pen);
        }
    }

    pub fn clear(&self, color: Color) {
        // SAFETY: self.raw est valide pendant toute la vie de self (vaut pour les méthodes suivantes).
        unsafe { GdipGraphicsClear(self.raw, color) };
    }
    pub fn antialias(&self, on: bool) {
        // SAFETY: voir clear().
        unsafe { GdipSetSmoothingMode(self.raw, if on { SmoothingModeAntiAlias } else { SmoothingModeNone }) };
    }
    pub fn text_antialias(&self) {
        // SAFETY: voir clear().
        unsafe { GdipSetTextRenderingHint(self.raw, TextRenderingHintAntiAliasGridFit) };
    }
    /// 1 bilinéaire, 6 bilinéaire soignée, 7 bicubique soignée.
    pub fn interpolation(&self, mode: i32) {
        // SAFETY: voir clear().
        unsafe { GdipSetInterpolationMode(self.raw, InterpolationMode(mode)) };
    }
    pub fn half_pixel(&self) {
        // SAFETY: voir clear().
        unsafe { GdipSetPixelOffsetMode(self.raw, PixelOffsetModeHalf) };
    }
    pub fn save(&self) -> u32 {
        let mut state = 0;
        // SAFETY: voir clear().
        unsafe { GdipSaveGraphics(self.raw, &mut state) };
        state
    }
    pub fn restore(&self, state: u32) {
        // SAFETY: voir clear().
        unsafe { GdipRestoreGraphics(self.raw, state) };
    }
    pub fn translate(&self, x: f32, y: f32) {
        // SAFETY: voir clear().
        unsafe { GdipTranslateWorldTransform(self.raw, x, y, MatrixOrderPrepend) };
    }
    pub fn scale(&self, x: f32, y: f32) {
        // SAFETY: voir clear().
        unsafe { GdipScaleWorldTransform(self.raw, x, y, MatrixOrderPrepend) };
    }
    pub fn rotate(&self, degrees: f32) {
        // SAFETY: voir clear().
        unsafe { GdipRotateWorldTransform(self.raw, degrees, MatrixOrderPrepend) };
    }
    pub fn reset(&self) {
        // SAFETY: voir clear().
        unsafe { GdipResetWorldTransform(self.raw) };
    }
    pub fn clip_path(&self, path: &Path) {
        // SAFETY: voir clear().
        unsafe { GdipSetClipPath(self.raw, path.0, CombineModeIntersect) };
    }
    pub fn clip(&self, x: f32, y: f32, w: f32, h: f32) {
        // SAFETY: voir clear().
        unsafe { GdipSetClipRect(self.raw, x, y, w, h, CombineModeIntersect) };
    }

    pub fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        // SAFETY: voir clear().
        self.brush(color, |b| unsafe {
            GdipFillRectangle(self.raw, b, x, y, w, h);
        });
    }
    pub fn fill_ellipse(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        // SAFETY: voir clear().
        self.brush(color, |b| unsafe {
            GdipFillEllipse(self.raw, b, x, y, w, h);
        });
    }
    pub fn fill_path(&self, path: &Path, color: Color) {
        // SAFETY: voir clear().
        self.brush(color, |b| unsafe {
            GdipFillPath(self.raw, b, path.0);
        });
    }
    pub fn fill_polygon(&self, points: &[(f32, f32)], color: Color) {
        let points: Vec<PointF> = points.iter().map(|&(x, y)| PointF { X: x, Y: y }).collect();
        // SAFETY: le tableau vit pendant l'appel.
        self.brush(color, |b| unsafe {
            GdipFillPolygon(self.raw, b, points.as_ptr(), points.len() as i32, FillModeAlternate);
        });
    }
    pub fn round_rect(&self, r: Rect, d: f32, color: Color) {
        self.fill_path(&Path::rounded(r, d), color);
    }
    /// Dégradé à plusieurs couleurs dans `area`, incliné de `angle` degrés.
    pub fn gradient_path(&self, path: &Path, area: (f32, f32, f32, f32), angle: f32, stops: &[(f32, Color)]) {
        let area = RectF { X: area.0, Y: area.1, Width: area.2, Height: area.3 };
        let positions: Vec<f32> = stops.iter().map(|s| s.0).collect();
        let colors: Vec<u32> = stops.iter().map(|s| s.1).collect();
        // SAFETY: tableaux de même longueur ; pinceau détruit après usage.
        unsafe {
            let mut brush = null_mut();
            GdipCreateLineBrushFromRectWithAngle(&area, 0, 0, angle, false, WrapModeTile, &mut brush);
            GdipSetLinePresetBlend(brush, colors.as_ptr(), positions.as_ptr(), stops.len() as i32);
            GdipFillPath(self.raw, brush as *mut GpBrush, path.0);
            GdipDeleteBrush(brush as *mut GpBrush);
        }
    }

    pub fn path(&self, path: &Path, s: Stroke) {
        // SAFETY: voir clear().
        self.pen(s, |p| unsafe {
            GdipDrawPath(self.raw, p, path.0);
        });
    }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, s: Stroke) {
        // SAFETY: voir clear().
        self.pen(s, |p| unsafe {
            GdipDrawLine(self.raw, p, x1, y1, x2, y2);
        });
    }
    pub fn lines(&self, points: &[(f32, f32)], s: Stroke) {
        let points: Vec<PointF> = points.iter().map(|&(x, y)| PointF { X: x, Y: y }).collect();
        // SAFETY: le tableau vit pendant l'appel.
        self.pen(s, |p| unsafe {
            GdipDrawLines(self.raw, p, points.as_ptr(), points.len() as i32);
        });
    }
    pub fn ellipse(&self, x: f32, y: f32, w: f32, h: f32, s: Stroke) {
        // SAFETY: voir clear().
        self.pen(s, |p| unsafe {
            GdipDrawEllipse(self.raw, p, x, y, w, h);
        });
    }
    pub fn arc(&self, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32, s: Stroke) {
        // SAFETY: voir clear().
        self.pen(s, |p| unsafe {
            GdipDrawArc(self.raw, p, x, y, w, h, start, sweep);
        });
    }

    pub fn image(&self, image: &Bitmap, x: f32, y: f32, w: f32, h: f32) {
        // SAFETY: voir clear().
        unsafe { GdipDrawImageRect(self.raw, image.raw as *mut GpImage, x, y, w, h) };
    }
    pub fn image_unscaled(&self, image: &Bitmap, x: i32, y: i32) {
        self.image(image, x as f32, y as f32, image.w as f32, image.h as f32);
    }
    /// Partie `from` de l'image vers `to`, avec une opacité.
    pub fn image_part(&self, image: &Bitmap, to: Rect, from: Rect, opacity: f32) {
        // SAFETY: attributs créés puis libérés autour du dessin.
        unsafe {
            // Sans transparence demandée, aucun attribut : mêmes bords qu'en GDI+ direct.
            let mut attributes = null_mut();
            if opacity < 1.0 {
                let mut matrix = ColorMatrix::default();
                for i in 0..5 {
                    matrix.m[i * 5 + i] = 1.0;
                }
                matrix.m[18] = opacity;
                GdipCreateImageAttributes(&mut attributes);
                GdipSetImageAttributesColorMatrix(
                    attributes,
                    ColorAdjustTypeDefault,
                    true,
                    &matrix,
                    std::ptr::null(),
                    ColorMatrixFlagsDefault,
                );
            }
            GdipDrawImageRectRectI(
                self.raw,
                image.raw as *mut GpImage,
                to.x,
                to.y,
                to.w,
                to.h,
                from.x,
                from.y,
                from.w,
                from.h,
                UnitPixel,
                attributes,
                0,
                null_mut(),
            );
            GdipDisposeImageAttributes(attributes);
        }
    }

    fn font<T>(family: &str, size: f32, bold: bool, use_font: impl FnOnce(*mut GpFont) -> T) -> T {
        let name = wide(family);
        let (mut family_ptr, mut font) = (null_mut(), null_mut());
        // SAFETY: famille et police créées puis libérées autour de l'usage.
        unsafe {
            if GdipCreateFontFamilyFromName(PCWSTR(name.as_ptr()), null_mut(), &mut family_ptr) != Ok {
                GdipCreateFontFamilyFromName(w!("Segoe UI"), null_mut(), &mut family_ptr);
            }
            GdipCreateFont(family_ptr, size, bold as i32, UnitPixel, &mut font);
            let out = use_font(font);
            GdipDeleteFont(font);
            GdipDeleteFontFamily(family_ptr);
            out
        }
    }

    /// Texte GDI+ centré sur un point (`Graphics.DrawString`).
    pub fn string(&self, text: &str, family: &str, size: f32, bold: bool, color: Color, x: f32, y: f32) {
        let text = wide(text);
        Self::font(family, size, bold, |font| {
            // SAFETY: chaîne terminée par zéro, format libéré après usage.
            self.brush(color, |brush| unsafe {
                let mut format = null_mut();
                GdipCreateStringFormat(0, 0, &mut format);
                GdipSetStringFormatAlign(format, StringAlignmentCenter);
                GdipSetStringFormatLineAlign(format, StringAlignmentCenter);
                let layout = RectF { X: x, Y: y, Width: 0.0, Height: 0.0 };
                GdipDrawString(self.raw, PCWSTR(text.as_ptr()), -1, font, &layout, format, brush);
                GdipDeleteStringFormat(format);
            });
        });
    }

    /// Texte GDI (ClearType), comme `TextRenderer.DrawText`. Ignore les transformations.
    pub fn text(&self, text: &str, font: TextFont, r: Rect, color: Color, flags: DRAW_TEXT_FORMAT) {
        let mut hdc = HDC::default();
        // SAFETY: le HDC est rendu avant de quitter le bloc.
        unsafe {
            GdipGetDC(self.raw, &mut hdc);
            with_font(hdc, font, |hdc| {
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, COLORREF((color & 0xff) << 16 | color & 0xff00 | color >> 16 & 0xff));
                let mut buffer = wide(text);
                let end = buffer.len() - 1;
                let mut area = r.win();
                DrawTextW(hdc, &mut buffer[..end], &mut area, flags | DT_NOPREFIX | DT_SINGLELINE);
            });
            GdipReleaseDC(self.raw, hdc);
        }
    }

    pub fn text_width(&self, text: &str, font: TextFont) -> i32 {
        let mut hdc = HDC::default();
        let mut size = Default::default();
        // SAFETY: le HDC est rendu avant de quitter le bloc.
        unsafe {
            GdipGetDC(self.raw, &mut hdc);
            with_font(hdc, font, |hdc| {
                let buffer = wide(text);
                let _ = GetTextExtentPoint32W(hdc, &buffer[..buffer.len() - 1], &mut size);
            });
            GdipReleaseDC(self.raw, hdc);
        }
        size.cx
    }
}

#[derive(Clone, Copy)]
pub struct TextFont {
    pub family: &'static str,
    pub px: f32,
    pub bold: bool,
}

pub const fn font(family: &'static str, px: f32, bold: bool) -> TextFont {
    TextFont { family, px, bold }
}

/// # Safety
/// `hdc` doit être un contexte valide.
unsafe fn with_font(hdc: HDC, f: TextFont, draw: impl FnOnce(HDC)) {
    let name = wide(f.family);
    let handle = CreateFontW(
        -(f.px.round() as i32),
        0,
        0,
        0,
        if f.bold { 700 } else { 400 },
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        0,
        PCWSTR(name.as_ptr()),
    );
    let old = SelectObject(hdc, handle);
    draw(hdc);
    SelectObject(hdc, old);
    let _ = DeleteObject(handle);
}

/// Coins arrondis de Windows 11.
pub fn round_window(hwnd: windows::Win32::Foundation::HWND) {
    let preference = 2i32;
    // SAFETY: attribut entier documenté ; ignoré sur les anciens Windows.
    unsafe {
        let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
            &preference as *const i32 as *const _,
            4,
        );
    }
}
