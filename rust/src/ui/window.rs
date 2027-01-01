//! Application.cs, Window.cs et les gestionnaires de souris.

use super::art::{self, THEMES};
use super::data::LABELS;
use super::gdi::*;
use super::panel::{Hit, Panel, Voice};
use super::popup::{self, Kind, Row};
use super::system::{self, Language};
use crate::dsp;
use crate::engine::{self, Engine, Shared, Status};
use crate::play::Player;
use crate::update;
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
const WM_ENGINE: u32 = WM_APP + 2;
const WM_SHOW: u32 = WM_APP + 3;
const WM_QUIT_APP: u32 = WM_APP + 4;
const WM_UPDATE: u32 = WM_APP + 5;
const WM_INSTALL: u32 = WM_APP + 6;
const WM_MIX: u32 = WM_APP + 7;
const FEEDBACK: usize = 1;
const FRAME: usize = 2;

const MAIN_CLASS: PCWSTR = w!("MicFilterPanel");
const MENU_CLASS: PCWSTR = w!("MicFilterMenu");
const SHOW_EVENT: PCWSTR = w!(r"Local\FifineRNNoise4Show");
const QUIT_EVENT: PCWSTR = w!("Hushfin.Quit");
const MUTEX: PCWSTR = w!(r"Local\FifineRNNoise4UI");

#[derive(Clone)]
enum Choice {
    Microphone(String),
    Language(usize),
    Theme(usize),
    Open,
    Listen,
    Startup,
    Quit,
}

struct Menu {
    hwnd: HWND,
    rows: Vec<Row>,
    choices: Vec<Choice>,
    hover: Option<usize>,
    scale: f32,
    opened: Instant,
    /// Le menu de la zone de notification, ou un choix de la fenêtre (fondu).
    tray: bool,
}

struct Transition {
    start: Instant,
    raw: f32,
    switch: f32,
    slide: f32,
}

#[derive(Default)]
struct Drag {
    window: Option<(i32, i32)>,
    dial: bool,
    angle: f64,
    last: f64,
}

struct App {
    hwnd: HWND,
    panel: Panel,
    shared: Option<Arc<Shared>>,
    icon: Bitmap,
    tray_icon: HICON,
    menu: Option<Menu>,
    picker_hwnd: HWND,
    drag: Drag,
    pressed: Hit,
    wheel: i32,
    positioned: bool,
    motion: Option<(Instant, f64)>,
    transition: Option<Transition>,
    player: Option<Player>,
    clip_deadline: Option<Instant>,
    sampled: Instant,
    clock: Instant,
    download: Arc<AtomicI32>,
    update: Arc<Mutex<Option<Vec<u8>>>>,
    install_hidden: Option<bool>,
    previous_level: i32,
    closed_picker: Option<Instant>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn animations_allowed() -> bool {
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    let mut enabled = BOOL(0);
    let mut contrast = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    // SAFETY: tampons de la taille attendue par chaque paramètre.
    unsafe {
        let ok = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut _ as *mut c_void),
            Default::default(),
        );
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some(&mut contrast as *mut _ as *mut c_void),
            Default::default(),
        );
        ok.is_ok() && enabled.as_bool() && contrast.dwFlags.0 & HCF_HIGHCONTRASTON.0 == 0
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    // SAFETY: sortie valide.
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

fn work_area(monitor: HMONITOR) -> RECT {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: structure de la taille annoncée.
    unsafe {
        let _ = GetMonitorInfoW(monitor, &mut info);
    }
    info.rcWork
}

fn window_rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    // SAFETY: fenêtre du processus, sortie valide.
    unsafe {
        let _ = GetWindowRect(hwnd, &mut r);
    }
    r
}

fn invalidate(hwnd: HWND) {
    // SAFETY: fenêtre du processus.
    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }
}

fn point(l: LPARAM) -> (i32, i32) {
    ((l.0 & 0xffff) as i16 as i32, ((l.0 >> 16) & 0xffff) as i16 as i32)
}

impl App {
    fn visible(&self) -> bool {
        // SAFETY: fenêtre du processus.
        unsafe { IsWindowVisible(self.hwnd).as_bool() && !IsIconic(self.hwnd).as_bool() }
    }

    fn level(&self) -> i32 {
        self.panel.level
    }

    fn dpi_scale(&self) -> f32 {
        // SAFETY: fenêtre du processus.
        unsafe { GetDpiForWindow(self.hwnd) as f32 / 96.0 }
    }

    fn fit(&mut self) {
        self.panel.scale = self.dpi_scale();
        let (w, h) = self.panel.size();
        let r = window_rect(self.hwnd);
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, r.left, r.top, w, h, SWP_NOACTIVATE);
        }
        invalidate(self.hwnd);
    }

    fn keep_visible(&self) {
        // SAFETY: fenêtre du processus.
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                return;
            }
            let r = window_rect(self.hwnd);
            let area = work_area(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST));
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let x = r.left.clamp(area.left, area.left.max(area.right - w));
            let y = r.top.clamp(area.top, area.top.max(area.bottom - h));
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    fn move_to(&self, x: i32, y: i32) {
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    fn restore(&mut self) {
        // SAFETY: fenêtre du processus.
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
        }
        self.fit();
        if !self.positioned {
            // SAFETY: point de l'écran.
            let monitor = unsafe { MonitorFromPoint(cursor(), MONITOR_DEFAULTTONEAREST) };
            let area = work_area(monitor);
            let (w, h) = self.panel.size();
            self.move_to(area.left + (area.right - area.left - w) / 2, area.top + (area.bottom - area.top - h) / 2);
            self.fit();
            let saved = system::read("position").and_then(|s| {
                let (x, y) = s.trim().split_once(',')?;
                Some((x.parse::<i32>().ok()?, y.parse::<i32>().ok()?))
            });
            if let Some((x, y)) = saved {
                let (w, h) = self.panel.size();
                let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
                // SAFETY: rectangle valide.
                let area = work_area(unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST) });
                if r.left >= area.left && r.top >= area.top && r.right <= area.right && r.bottom <= area.bottom {
                    self.move_to(x, y);
                    self.fit();
                }
            }
            self.positioned = true;
        }
        self.keep_visible();
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.sync_window();
    }

    fn remember(&self) {
        // SAFETY: fenêtre du processus.
        if unsafe { IsIconic(self.hwnd).as_bool() } {
            return;
        }
        let r = window_rect(self.hwnd);
        system::write("position", &format!("{},{}", r.left, r.top));
    }

    fn conceal(&mut self) {
        self.drag = Drag::default();
        // SAFETY: relâche la capture de ce fil.
        unsafe {
            let _ = ReleaseCapture();
        }
        self.panel.hover = Hit::None;
        self.close_menu();
        if self.panel.preferences {
            self.preferences(false);
        }
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.sync_window();
    }

    /// Après un changement de visibilité : rien ne tourne fenêtre cachée.
    fn sync_window(&mut self) {
        if !self.visible() {
            self.finish_transition();
            self.settle();
            self.close_menu();
            self.panel.hover = Hit::None;
        }
        self.panel.gaze = (0.0, 0.0);
        self.sync_feedback();
        invalidate(self.hwnd);
    }

    fn following(&self) -> bool {
        self.visible() && animations_allowed()
    }

    fn sync_feedback(&mut self) {
        let run = self.visible() && self.panel.update_percent < 0;
        if let Some(shared) = &self.shared {
            shared.meter(run && !self.panel.preferences);
            shared.take_peak();
        }
        self.panel.slider.transmitted = 0.0;
        self.sampled = Instant::now();
        self.scene_tick();
        let needed = run && (!self.panel.preferences || self.following()) || self.clip_deadline.is_some();
        // SAFETY: minuteries attachées à la fenêtre du processus.
        unsafe {
            if needed {
                SetTimer(self.hwnd, FEEDBACK, 33, None);
            } else {
                let _ = KillTimer(self.hwnd, FEEDBACK);
            }
        }
    }

    fn scene_tick(&mut self) {
        let now = self.clock.elapsed().as_secs_f64();
        let active = self.panel.skin != 0 && !self.panel.preferences && self.following();
        let moving = active;
        self.panel.slider.seconds = if moving { now } else { 0.0 };
        let changed = self.panel.slider.moving_art != moving;
        self.panel.slider.moving_art = moving;
        if changed || moving && self.motion.is_none() {
            invalidate(self.hwnd);
        }
        let phase = now % 11.5;
        let next = if active {
            (1.0 - (phase - 3.8).abs().min((phase - 9.8).abs()) / 0.105).max(0.0) as f32
        } else {
            0.0
        };
        if next != self.panel.blink {
            self.panel.blink = next;
            invalidate(self.hwnd);
        }
    }

    /// Le regard suit le curseur.
    fn gaze(&mut self) {
        let mut p = cursor();
        // SAFETY: conversion vers la fenêtre du processus.
        unsafe {
            let _ = ScreenToClient(self.hwnd, &mut p);
        }
        let mut x = (p.x as f32 / self.panel.scale) as i32;
        let mut y = (p.y as f32 / self.panel.scale) as i32;
        if !self.panel.preferences && self.panel.skin != 0 {
            x += if matches!(self.panel.skin, 1 | 5) { -43 } else { -19 };
            y += -14;
        }
        let (dx, dy) = (x as f32 - 38.0, y as f32 - 27.0);
        // Atteint les deux côtés même fenêtre collée au bord de l'écran.
        let a = dx / (dx.abs() + if dx < 0.0 { 10.0 } else { 55.0 });
        let b = dy / (dy.abs() + if dy < 0.0 { 10.0 } else { 70.0 });
        let (a, b) = ((a * 16.0).round() / 16.0, (b * 16.0).round() / 16.0);
        if (a, b) == self.panel.gaze {
            return;
        }
        let approach = |from: f32, to: f32| if (to - from).abs() < 0.02 { to } else { from + (to - from) * 0.45 };
        self.panel.gaze = (approach(self.panel.gaze.0, a), approach(self.panel.gaze.1, b));
        invalidate(self.hwnd);
    }

    // ---------- Cadran ----------

    fn settle(&mut self) {
        self.motion = None;
        let level = self.level();
        let s = &mut self.panel.slider;
        s.lean = 0.0;
        s.displayed = level as f64;
        s.origin = level as f64;
        s.target = level;
        invalidate(self.hwnd);
    }

    fn animate_to_level(&mut self) {
        let level = self.level();
        self.panel.slider.transmitted = 0.0;
        self.sampled = Instant::now();
        if !self.visible() || !animations_allowed() {
            self.settle();
            return;
        }
        if self.panel.slider.target == level && self.motion.is_some() {
            return;
        }
        let s = &mut self.panel.slider;
        s.previous_lean = s.lean;
        s.target = level;
        s.origin = s.displayed;
        if level as f64 == s.origin {
            self.settle();
        } else {
            self.motion = Some((Instant::now(), 0.0));
            self.frames(true);
        }
    }

    fn frames(&self, on: bool) {
        // SAFETY: minuterie attachée à la fenêtre du processus.
        unsafe {
            if on {
                SetTimer(self.hwnd, FRAME, 15, None);
            } else {
                let _ = KillTimer(self.hwnd, FRAME);
            }
        }
    }

    fn advance_motion(&mut self) {
        let Some((started, _)) = self.motion else { return };
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        let themed = self.panel.skin != 0;
        let duration = if themed { 310.0 } else { 165.0 };
        if elapsed >= if themed { 1250.0 } else { duration } {
            self.settle();
            return;
        }
        let s = &mut self.panel.slider;
        let t = (1.0 - elapsed / duration).max(0.0);
        let seconds = elapsed / 1000.0;
        s.lean = (s.previous_lean * (seconds * 15.0).cos()
            + ((s.target as f64 - s.origin) / 22.5).clamp(-1.0, 1.0) * (seconds * 15.0).sin())
            * (-3.7 * seconds).exp();
        s.displayed = s.target as f64 + (s.origin - s.target as f64) * t * t * t;
        invalidate(self.hwnd);
    }

    fn apply_level(&mut self, value: i32) {
        self.panel.level = value;
        if let Some(shared) = &self.shared {
            shared.set_level(value);
        }
    }

    fn save_level(&self) {
        system::write("txt", &self.level().to_string());
    }

    fn select_level(&mut self, value: i32) {
        let value = value.clamp(0, 100);
        if self.level() == value {
            return;
        }
        if value == 0 {
            self.previous_level = self.level();
        }
        self.apply_level(value);
        self.animate_to_level();
        self.sync_picker();
        self.refresh_tray();
        if !self.drag.dial {
            self.save_level();
        }
        invalidate(self.hwnd);
    }

    fn dial_down(&mut self, x: i32, y: i32) -> bool {
        if !self.panel.dial_visible() || !self.panel.dial().contains(x, y) {
            return false;
        }
        if self.panel.skin >= 2 {
            let Some(value) = self.panel.linear_level(x, y, false) else { return true };
            self.drag.dial = true;
            self.capture();
            self.select_level(20 * (value / 20.0).round() as i32);
            return true;
        }
        let Some(initial) = self.panel.angle_at(x, y, false) else { return true };
        let sweep = if self.panel.skin == 1 { 270.0 } else { 254.0 };
        // Accepte tout le repère final, ignore le secteur vide.
        if initial > sweep + 7.0 && initial < 353.0 {
            return true;
        }
        self.drag.last = initial;
        self.drag.angle = if initial >= 353.0 { 0.0 } else { initial.min(sweep) };
        self.drag.dial = true;
        self.capture();
        self.select_level(20 * (self.drag.angle * 5.0 / sweep).round() as i32);
        true
    }

    fn dial_move(&mut self, x: i32, y: i32) {
        if self.panel.skin >= 2 {
            if let Some(value) = self.panel.linear_level(x, y, true) {
                if (value - self.level() as f64).abs() > 11.0 {
                    self.select_level(20 * (value / 20.0).round() as i32);
                }
            }
            return;
        }
        let sweep: f64 = if self.panel.skin == 1 { 270.0 } else { 254.0 };
        let Some(current) = self.panel.angle_at(x, y, true) else { return };
        // Écarts déroulés : traverser le vide du bas ne saute pas à l'autre bout.
        let mut delta = (current - self.drag.last) % 360.0;
        if delta > 180.0 {
            delta -= 360.0;
        } else if delta < -180.0 {
            delta += 360.0;
        }
        self.drag.last = current;
        self.drag.angle = (self.drag.angle + delta).clamp(sweep - 360.0, 360.0);
        let value = (self.drag.angle / sweep * 100.0).clamp(0.0, 100.0);
        if (value - self.level() as f64).abs() > 11.0 {
            self.select_level(20 * (value / 20.0).round() as i32);
        }
    }

    fn capture(&self) {
        // SAFETY: fenêtre du processus.
        unsafe {
            SetCapture(self.hwnd);
        }
    }

    // ---------- Pages ----------

    fn start_transition(&mut self, page: bool) {
        let target = if self.level() == 0 { 1.0 } else { 0.0 };
        if !self.visible() || !animations_allowed() {
            self.finish_transition();
            return;
        }
        if page {
            self.panel.switch_amount = if self.panel.startup { 1.0 } else { 0.0 };
        }
        if !page && target == self.panel.raw_amount && (self.panel.switch_amount == 1.0) == self.panel.startup {
            return;
        }
        let slide = if page { self.panel.px(12) as f32 } else { 0.0 };
        self.transition =
            Some(Transition { start: Instant::now(), raw: self.panel.raw_amount, switch: self.panel.switch_amount, slide });
        self.panel.slide = slide as i32;
        self.frames(true);
        invalidate(self.hwnd);
    }

    fn advance_transition(&mut self) {
        let Some(t) = &self.transition else { return };
        let progress = t.start.elapsed().as_secs_f64() * 1000.0 / 145.0;
        if progress >= 1.0 || !self.visible() {
            self.finish_transition();
            invalidate(self.hwnd);
            return;
        }
        let left = (1.0 - progress).powi(3) as f32;
        let switch = if self.panel.startup { 1.0 } else { 0.0 };
        let raw = if self.panel.level == 0 { 1.0 } else { 0.0 };
        self.panel.switch_amount = switch + (t.switch - switch) * left;
        self.panel.raw_amount = raw + (t.raw - raw) * left;
        self.panel.slide = (t.slide * left).round() as i32;
        invalidate(self.hwnd);
    }

    fn finish_transition(&mut self) {
        self.transition = None;
        self.panel.slide = 0;
        self.panel.raw_amount = if self.panel.level == 0 { 1.0 } else { 0.0 };
        self.panel.switch_amount = if self.panel.startup { 1.0 } else { 0.0 };
    }

    fn sync_picker(&mut self) {
        let target = if self.level() == 0 { 1.0 } else { 0.0 };
        if target != self.panel.raw_amount && self.transition.is_none() {
            self.start_transition(false);
        }
    }

    fn preferences(&mut self, open: bool) {
        if self.panel.update_percent >= 0 && open {
            return;
        }
        self.close_menu();
        let changed = self.panel.preferences != open;
        self.panel.preferences = open;
        if open {
            self.panel.startup = system::startup(None);
            self.panel.auto_update = system::auto_update();
        } else {
            self.clear_clip();
        }
        self.panel.hover = Hit::None;
        self.fit();
        if self.visible() {
            self.keep_visible();
        }
        self.sync_feedback();
        if changed {
            self.start_transition(true);
        }
        invalidate(self.hwnd);
    }

    fn toggle_raw(&mut self) {
        let level = self.level();
        if level > 0 {
            self.previous_level = level;
            self.apply_level(0);
        } else {
            self.apply_level(self.previous_level);
        }
        self.animate_to_level();
        self.start_transition(false);
        self.save_level();
        self.refresh_tray();
        invalidate(self.hwnd);
    }

    // ---------- Essai vocal ----------

    fn clear_clip(&mut self) {
        self.player = None;
        self.clip_deadline = None;
        self.panel.voice = Voice::default();
        if let Some(shared) = &self.shared {
            shared.clear_clip();
        }
    }

    fn record(&mut self) {
        self.clear_clip();
        match &self.shared {
            Some(shared) => {
                shared.record();
                // Neuf secondes pour en enregistrer cinq.
                self.clip_deadline = Some(Instant::now() + std::time::Duration::from_secs(9));
                self.panel.voice.clip = true;
            }
            None => self.panel.voice.error = 30,
        }
        self.sync_feedback();
        invalidate(self.hwnd);
    }

    fn play(&mut self, filtered: bool) {
        self.player = None;
        self.panel.voice.error = 0;
        self.panel.voice.playing = 0;
        if let Some(track) = self.shared.as_ref().and_then(|s| s.track(filtered)) {
            self.player = Some(Player::start(track));
            self.panel.voice.playing = if filtered { 2 } else { 1 };
        }
        invalidate(self.hwnd);
    }

    fn tick_voice(&mut self) {
        if let Some(player) = &self.player {
            if player.done() {
                if player.failed() {
                    self.panel.voice.error = 31;
                }
                self.player = None;
                self.panel.voice.playing = 0;
                invalidate(self.hwnd);
            }
        }
        let Some(deadline) = self.clip_deadline else { return };
        let state = self.shared.as_ref().and_then(|s| s.clip());
        match state {
            Some(state) if !state.ready && Instant::now() < deadline => {
                self.panel.voice.seconds = state.seconds;
                invalidate(self.hwnd);
            }
            Some(state) if state.ready && !self.panel.voice.ready => {
                self.panel.voice.ready = true;
                self.panel.voice.percent = state.percent;
                // L'essai est oublié au bout d'une minute.
                self.clip_deadline = Some(Instant::now() + std::time::Duration::from_secs(60));
                invalidate(self.hwnd);
            }
            Some(state) if state.ready && Instant::now() < deadline => {}
            other => {
                let interrupted = !other.is_some_and(|s| s.ready);
                self.clear_clip();
                if interrupted {
                    self.panel.voice.error = 32;
                }
                self.sync_feedback();
                invalidate(self.hwnd);
            }
        }
    }

    fn feedback(&mut self) {
        self.tick_voice();
        if !self.visible() {
            return;
        }
        if self.panel.update_percent >= 0 {
            return;
        }
        if !self.panel.preferences {
            let peak = self.shared.as_ref().map_or(0.0, |s| s.take_peak());
            let now = Instant::now();
            let elapsed = now.duration_since(self.sampled).as_secs_f32();
            self.sampled = now;
            if self.panel.read_meter(peak, elapsed) {
                invalidate(self.hwnd);
            }
        }
        if self.panel.skin != 0 && !self.panel.preferences && self.following() {
            self.scene_tick();
        }
        if self.following() {
            self.gaze();
        }
    }

    fn frame(&mut self) {
        self.advance_motion();
        self.advance_transition();
        let mut busy = self.motion.is_some() || self.transition.is_some();
        if self.panel.update_percent >= 0 {
            let target = self.panel.update_percent.max(0) as f32;
            self.panel.update_shown += (target - self.panel.update_shown) * 0.36;
            if !self.visible() || (target - self.panel.update_shown).abs() < 0.4 {
                self.panel.update_shown = target;
            } else {
                busy = true;
            }
            invalidate(self.hwnd);
        }
        if self.menu.as_ref().is_some_and(|m| !m.tray && m.opened.elapsed().as_millis() < 150) {
            busy = true;
            self.fade_menu();
        }
        if !busy {
            self.fade_menu();
            self.frames(false);
        }
    }

    // ---------- Menus ----------

    fn fade_menu(&self) {
        let Some(menu) = &self.menu else { return };
        let t = (menu.opened.elapsed().as_secs_f32() / 0.120).min(1.0);
        let alpha = if menu.tray { 1.0 } else { 0.54 + 0.46 * t };
        // SAFETY: fenêtre à couches du processus.
        unsafe {
            let _ = SetLayeredWindowAttributes(menu.hwnd, COLORREF(0), (alpha * 255.0) as u8, LWA_ALPHA);
        }
    }

    fn close_menu(&mut self) {
        if self.menu.take().is_some() {
            // SAFETY: fenêtre du processus.
            unsafe {
                let _ = ShowWindow(self.picker_hwnd, SW_HIDE);
            }
        }
    }

    /// `anchor` en coordonnées d'écran ; `left` : le menu s'étend vers la gauche.
    fn show_menu(&mut self, rows: Vec<Row>, choices: Vec<Choice>, anchor: POINT, left: bool, tray: bool) {
        // SAFETY: fenêtre du processus.
        let scale = unsafe {
            let monitor = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
            let (mut x, mut y) = (96, 96);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            x as f32 / 96.0
        };
        let (w, h) = popup::size(&rows, scale);
        // SAFETY: point de l'écran.
        let area = work_area(unsafe { MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST) });
        let mut x = if left { anchor.x - w } else { anchor.x };
        let mut y = anchor.y;
        if tray || y + h > area.bottom {
            y = anchor.y - h;
        }
        x = x.clamp(area.left, area.left.max(area.right - w));
        y = y.clamp(area.top, area.top.max(area.bottom - h));
        self.menu = Some(Menu { hwnd: self.picker_hwnd, rows, choices, hover: None, scale, opened: Instant::now(), tray });
        self.fade_menu();
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = SetWindowPos(self.picker_hwnd, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
            let _ = SetForegroundWindow(self.picker_hwnd);
        }
        invalidate(self.picker_hwnd);
        self.frames(true);
    }

    fn client_to_screen(&self, x: i32, y: i32) -> POINT {
        let mut p = POINT { x, y };
        // SAFETY: fenêtre du processus.
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut p);
        }
        p
    }

    fn pick_microphone(&mut self) {
        let devices = engine::microphones().unwrap_or_default();
        let current = self.shared.as_ref().map(|s| s.source()).unwrap_or_default();
        let mut rows = Vec::new();
        let mut choices = Vec::new();
        let first = self.panel.t(if devices.is_empty() { 30 } else { 27 });
        let mut row = Row::new(Kind::Microphone, first);
        row.enabled = !devices.is_empty();
        row.checked = current.is_empty() && row.enabled;
        rows.push(row);
        choices.push(Choice::Microphone(String::new()));
        for device in devices {
            let mut row = Row::new(Kind::Microphone, &device.label);
            row.checked = device.id == current;
            rows.push(row);
            choices.push(Choice::Microphone(device.id));
        }
        let select = self.panel.select();
        let anchor = self.client_to_screen(select.x + select.w, select.y + select.h + self.panel.px(5));
        self.show_menu(rows, choices, anchor, true, false);
    }

    fn languages(&mut self) {
        let rows = LABELS
            .iter()
            .enumerate()
            .map(|(i, (code, _))| {
                let mut row = Row::new(Kind::Language, Language(i).text(0));
                row.tag = code.to_string();
                row.checked = self.panel.language.0 == i;
                row
            })
            .collect();
        let choices = (0..LABELS.len()).map(Choice::Language).collect();
        let anchor = self.client_to_screen(self.panel.px(196), self.panel.px(117));
        self.show_menu(rows, choices, anchor, false, false);
    }

    fn themes(&mut self) {
        let rows = THEMES
            .iter()
            .enumerate()
            .map(|(i, (_, name))| {
                let mut row = Row::new(Kind::Theme, name);
                row.checked = self.panel.skin == i;
                row
            })
            .collect();
        let choices = (0..THEMES.len()).map(Choice::Theme).collect();
        let anchor = self.client_to_screen(self.panel.px(196), self.panel.px(201));
        self.show_menu(rows, choices, anchor, false, false);
    }

    fn tray_menu(&mut self) {
        let mut startup = Row::new(Kind::Toggle, self.panel.t(4));
        startup.checked = system::startup(None);
        let rows = vec![
            Row::new(Kind::Open, self.panel.t(17)),
            Row::new(Kind::Headset, self.panel.t(2)),
            startup,
            Row::new(Kind::Separator, ""),
            Row::new(Kind::Quit, self.panel.t(18)),
        ];
        let choices = vec![Choice::Open, Choice::Listen, Choice::Startup, Choice::Quit, Choice::Quit];
        self.show_menu(rows, choices, cursor(), true, true);
    }

    fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Microphone(id) => {
                system::write("mic", &id);
                if let Some(shared) = &self.shared {
                    shared.set_source(id);
                }
            }
            Choice::Language(i) => {
                self.panel.language = Language(i);
                system::set_preference("Language", self.panel.language.code());
                self.refresh_tray();
            }
            Choice::Theme(i) => {
                if i != self.panel.skin {
                    system::set_preference("Skin", THEMES[i].0);
                    self.panel.set_skin(i);
                    self.fit();
                    self.keep_visible();
                    self.sync_feedback();
                }
            }
            Choice::Open => self.restore(),
            Choice::Listen => {
                self.restore();
                self.preferences(true);
            }
            Choice::Startup => {
                self.panel.startup = system::startup(Some(!system::startup(None)));
                self.start_transition(false);
            }
            Choice::Quit => self.quit(),
        }
        invalidate(self.hwnd);
    }

    fn quit(&self) {
        // SAFETY: fin de la boucle de messages de ce fil.
        unsafe { PostQuitMessage(0) };
    }

    // ---------- Zone de notification ----------

    fn tray_data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.tray_icon,
            ..Default::default()
        };
        let text = format!("MicFilter {} % · {}", self.level(), self.panel.state_label());
        for (slot, c) in data.szTip.iter_mut().zip(text.encode_utf16().take(62)) {
            *slot = c;
        }
        data
    }

    fn refresh_tray(&self) {
        // SAFETY: structure complète.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &self.tray_data());
        }
    }

    fn engine_changed(&mut self) {
        if let Some(shared) = &self.shared {
            self.panel.status = shared.status();
            self.panel.mic = shared.microphone();
        }
        self.refresh_tray();
        invalidate(self.hwnd);
    }

    fn report_update(&mut self) {
        let value = self.download.load(Ordering::SeqCst);
        if value == self.panel.update_percent {
            return;
        }
        let entering = self.panel.update_percent < 0;
        self.panel.update_percent = value;
        if entering || value < 0 {
            self.close_menu();
            self.finish_transition();
            self.clear_clip();
            self.fit();
            self.sync_feedback();
            self.panel.update_shown = value.max(0) as f32;
        }
        self.frames(true);
        invalidate(self.hwnd);
    }

    // ---------- Messages ----------

    fn mouse_down(&mut self, x: i32, y: i32) {
        self.pressed = self.panel.hit(x, y);
        if self.pressed == Hit::None {
            if self.dial_down(x, y) {
                return;
            }
            if y < self.panel.px(60) {
                self.drag.window = Some((x, y));
                self.capture();
            }
        }
    }

    fn mouse_move(&mut self, x: i32, y: i32) {
        if let Some((dx, dy)) = self.drag.window {
            let p = cursor();
            self.move_to(p.x - dx, p.y - dy);
            return;
        }
        if self.drag.dial {
            self.dial_move(x, y);
            return;
        }
        let hit = self.panel.hit(x, y);
        if hit != self.panel.hover {
            self.panel.hover = hit;
            invalidate(self.hwnd);
        }
    }

    fn end_drag(&mut self) {
        if self.drag.window.take().is_some() {
            self.remember();
        }
        if std::mem::take(&mut self.drag.dial) {
            self.save_level();
        }
    }

    fn mouse_up(&mut self, x: i32, y: i32) {
        if self.drag.window.is_some() || self.drag.dial {
            if self.drag.dial {
                self.dial_move(x, y);
            }
            self.end_drag();
            // SAFETY: relâche la capture de ce fil.
            unsafe {
                let _ = ReleaseCapture();
            }
            return;
        }
        if self.pressed != self.panel.hit(x, y) {
            return;
        }
        match self.pressed {
            Hit::Select => {
                // Un second clic referme la liste au lieu de la rouvrir.
                if !self.closed_picker.take().is_some_and(|t| t.elapsed().as_millis() < 300) {
                    self.pick_microphone();
                }
            }
            Hit::Gear => self.preferences(!self.panel.preferences),
            Hit::Close => self.conceal(),
            // SAFETY: fenêtre du processus.
            Hit::Minimize => unsafe {
                let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            Hit::Raw => self.toggle_raw(),
            Hit::Locale => self.languages(),
            Hit::Appearance => self.themes(),
            Hit::Updates => {
                system::set_auto_update(!self.panel.auto_update);
                self.panel.auto_update = system::auto_update();
                invalidate(self.hwnd);
            }
            Hit::Boot => {
                self.panel.startup = system::startup(Some(!self.panel.startup));
                self.start_transition(false);
                invalidate(self.hwnd);
            }
            Hit::Record => self.record(),
            Hit::Before => self.play(false),
            Hit::After => self.play(true),
            Hit::None => {}
        }
    }

    fn paint(&mut self, hwnd: HWND) {
        let (w, h) = match &self.menu {
            Some(m) if hwnd == m.hwnd => popup::size(&m.rows, m.scale),
            _ if hwnd == self.hwnd => self.panel.size(),
            _ => (0, 0),
        };
        // SAFETY: cycle de dessin standard, objets GDI libérés dans l'ordre inverse.
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            if w > 0 && h > 0 {
                let memory = CreateCompatibleDC(dc);
                let bitmap = CreateCompatibleBitmap(dc, w, h);
                let old = SelectObject(memory, bitmap);
                {
                    let g = Graphics::from_hdc(memory);
                    match &self.menu {
                        Some(m) if hwnd == m.hwnd => popup::paint(&g, &m.rows, m.scale, m.hover, &self.icon),
                        _ => self.panel.paint(&g),
                    }
                }
                let _ = BitBlt(dc, 0, 0, w, h, memory, 0, 0, SRCCOPY);
                SelectObject(memory, old);
                let _ = DeleteObject(bitmap);
                let _ = DeleteDC(memory);
            }
            let _ = EndPaint(hwnd, &ps);
        }
    }

    fn menu_message(&mut self, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        let Some(menu) = &mut self.menu else { return false };
        match message {
            WM_MOUSEMOVE => {
                let hover = popup::row_at(&menu.rows, menu.scale, point(lparam).1);
                if hover != menu.hover {
                    menu.hover = hover;
                    invalidate(menu.hwnd);
                }
                true
            }
            WM_LBUTTONUP | WM_RBUTTONUP => {
                let choice = popup::row_at(&menu.rows, menu.scale, point(lparam).1).and_then(|i| menu.choices.get(i).cloned());
                if let Some(choice) = choice {
                    // Le démarrage automatique laisse le menu ouvert.
                    if matches!(choice, Choice::Startup) {
                        let on = system::startup(Some(!system::startup(None)));
                        self.panel.startup = on;
                        if let Some(menu) = &mut self.menu {
                            menu.rows[2].checked = on;
                            invalidate(menu.hwnd);
                        }
                        self.start_transition(false);
                    } else {
                        self.close_menu();
                        self.choose(choice);
                    }
                }
                true
            }
            WM_ACTIVATE if wparam.0 & 0xffff == WA_INACTIVE as usize => {
                let select = self.panel.select();
                let p = cursor();
                let origin = self.client_to_screen(0, 0);
                if select.contains(p.x - origin.x, p.y - origin.y) {
                    self.closed_picker = Some(Instant::now());
                }
                self.close_menu();
                true
            }
            _ => false,
        }
    }

    /// Rend vrai si le message est traité.
    fn message(&mut self, hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        if message == WM_PAINT {
            self.paint(hwnd);
            return true;
        }
        if message == WM_ERASEBKGND {
            return true;
        }
        if hwnd == self.picker_hwnd {
            return self.menu_message(message, wparam, lparam);
        }
        let (x, y) = point(lparam);
        match message {
            WM_LBUTTONDOWN => self.mouse_down(x, y),
            WM_MOUSEMOVE => {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: structure complète.
                unsafe {
                    let _ = TrackMouseEvent(&mut track);
                }
                self.mouse_move(x, y);
            }
            0x02A3 => {
                // WM_MOUSELEAVE
                self.panel.hover = Hit::None;
                invalidate(hwnd);
            }
            WM_LBUTTONUP => self.mouse_up(x, y),
            WM_CAPTURECHANGED => self.end_drag(),
            WM_MOUSEWHEEL => {
                let mut p = POINT { x, y };
                // SAFETY: fenêtre du processus.
                unsafe {
                    let _ = ScreenToClient(hwnd, &mut p);
                }
                if self.panel.dial_visible() && self.panel.dial().contains(p.x, p.y) {
                    self.wheel += ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                    let ticks = self.wheel / 120;
                    self.wheel %= 120;
                    if ticks != 0 {
                        self.select_level(self.level() + 20 * ticks);
                    }
                }
            }
            WM_SETCURSOR if (lparam.0 & 0xffff) as u32 == HTCLIENT => {
                let mut p = cursor();
                // SAFETY: fenêtre du processus ; curseurs système.
                unsafe {
                    let _ = ScreenToClient(hwnd, &mut p);
                    let hand = self.panel.hit(p.x, p.y) != Hit::None
                        || self.panel.dial_visible() && self.panel.dial().contains(p.x, p.y);
                    if let Ok(c) = LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }) {
                        SetCursor(c);
                    }
                }
            }
            WM_TIMER => match wparam.0 {
                FEEDBACK => self.feedback(),
                FRAME => self.frame(),
                _ => return false,
            },
            WM_CLOSE => self.conceal(),
            WM_SIZE => {
                self.sync_window();
                return false;
            }
            WM_DPICHANGED | WM_MIX => {
                self.close_menu();
                self.fit();
                self.finish_transition();
                self.keep_visible();
            }
            WM_DISPLAYCHANGE if self.visible() => self.keep_visible(),
            WM_POWERBROADCAST => {
                // PBT_APMRESUMEAUTOMATIC
                if wparam.0 == 0x12 {
                    if let Some(shared) = &self.shared {
                        shared.resume();
                    }
                }
                return false;
            }
            WM_QUERYENDSESSION => {
                self.save_level();
                return false;
            }
            WM_TRAY => match (lparam.0 & 0xffff) as u32 {
                WM_LBUTTONUP => {
                    if self.visible() {
                        self.conceal();
                    } else {
                        self.restore();
                    }
                }
                WM_RBUTTONUP => self.tray_menu(),
                _ => {}
            },
            WM_ENGINE => self.engine_changed(),
            WM_SHOW => self.restore(),
            WM_QUIT_APP => self.quit(),
            WM_UPDATE => self.report_update(),
            WM_INSTALL => {
                if system::auto_update() {
                    self.install_hidden = Some(!self.visible());
                    self.quit();
                }
            }
            _ => return false,
        }
        true
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Les messages envoyés pendant qu'un autre est traité passent à Windows.
    let handled = APP.with(|app| {
        app.try_borrow_mut()
            .ok()
            .and_then(|mut app| app.as_mut().map(|app| app.message(hwnd, message, wparam, lparam)))
            .unwrap_or(false)
    });
    if handled {
        return LRESULT(0);
    }
    if message == WM_DPICHANGED {
        let _ = PostMessageW(hwnd, WM_MIX, WPARAM(0), LPARAM(0));
    }
    DefWindowProcW(hwnd, message, wparam, lparam)
}

fn tray_icon() -> HICON {
    // L'icône est la ressource 1 de l'exécutable ; sinon le pixel art.
    // SAFETY: chargement d'une ressource du processus.
    unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        let size = GetSystemMetrics(SM_CXSMICON);
        if let Ok(h) = LoadImageW(module, PCWSTR(1 as *const u16), IMAGE_ICON, size, size, LR_DEFAULTCOLOR) {
            return HICON(h.0);
        }
    }
    let bitmap = Bitmap::new(16, 16);
    art::logo(&bitmap.graphics(), Rect::new(2, 0, 12, 16), 0.0, 0.0);
    bitmap.icon()
}

fn class(name: PCWSTR, style: WNDCLASS_STYLES) {
    // SAFETY: classe enregistrée une fois, procédure valide pour toute la durée.
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW {
            style,
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            hIcon: LoadIconW(instance, PCWSTR(1 as *const u16)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: name,
            ..Default::default()
        });
    }
}

fn create(name: PCWSTR, extended: WINDOW_EX_STYLE, style: WINDOW_STYLE) -> Option<HWND> {
    // SAFETY: classe enregistrée ; coins arrondis par le gestionnaire de fenêtres.
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let hwnd =
            CreateWindowExW(extended, name, w!("MicFilter"), style, 0, 0, 410, 275, None, None, instance, None).ok()?;
        let round = 2i32;
        let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(33), &round as *const _ as *const c_void, 4);
        Some(hwnd)
    }
}

/// Demande à l'instance en cours de quitter (`--quit`).
pub fn signal_quit() {
    // SAFETY: évènement nommé ouvert ou créé, puis fermé.
    unsafe {
        if let Ok(event) = CreateEventW(None, false, false, QUIT_EVENT) {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

/// Réveille la fenêtre quand l'un des évènements nommés est signalé.
fn watch(hwnd: HWND, event: HANDLE, message: u32) {
    let (hwnd, event) = (hwnd.0 as isize, event.0 as isize);
    std::thread::spawn(move || loop {
        // SAFETY: les poignées vivent autant que le processus.
        unsafe {
            if WaitForSingleObject(HANDLE(event as *mut c_void), INFINITE) != WAIT_OBJECT_0 {
                return;
            }
            let _ = PostMessageW(HWND(hwnd as *mut c_void), message, WPARAM(0), LPARAM(0));
        }
    });
}

fn post(hwnd: isize, message: u32) {
    // SAFETY: un message à une fenêtre disparue est simplement refusé.
    unsafe {
        let _ = PostMessageW(HWND(hwnd as *mut c_void), message, WPARAM(0), LPARAM(0));
    }
}

/// Dossier de l'exécutable : le module RNNoise y est installé.
fn module() -> Option<dsp::Module> {
    let exe = std::env::current_exe().ok()?;
    dsp::Module::load(&exe.parent()?.join("rnnoise_mono.dll")).ok()
}

pub fn run(args: &[String]) {
    // SAFETY: réglages du processus avant toute fenêtre.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    let silent = args.iter().any(|a| a == "--tray");
    // SAFETY: objets nommés conservés jusqu'à la fin du processus.
    let (single, show, quit) = unsafe {
        let Ok(single) = CreateMutexW(None, true, MUTEX) else { return };
        let owner = GetLastError() != ERROR_ALREADY_EXISTS;
        let (Ok(show), Ok(quit)) =
            (CreateEventW(None, false, false, SHOW_EVENT), CreateEventW(None, false, false, QUIT_EVENT))
        else {
            return;
        };
        if !owner {
            if !silent {
                let _ = SetEvent(show);
            }
            return;
        }
        (single, show, quit)
    };
    let _gdi = Gdiplus::start();
    let first = !system::exists("txt");
    let level = system::read("txt")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .map_or(100, |v| ((v + 10) / 20 * 20).clamp(0, 100));
    let source = system::read("mic").unwrap_or_default();

    class(MAIN_CLASS, WNDCLASS_STYLES(0));
    class(MENU_CLASS, CS_DROPSHADOW);
    let Some(hwnd) = create(MAIN_CLASS, WS_EX_TOPMOST | WS_EX_APPWINDOW, WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU) else {
        return;
    };
    let Some(picker) = create(MENU_CLASS, WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED, WS_POPUP) else { return };

    let mut panel = Panel::new(Language::load(), level);
    let skin = system::preference("Skin");
    panel.set_skin(skin.and_then(|s| THEMES.iter().position(|(id, _)| *id == s)).unwrap_or(0));
    panel.startup = system::startup(None);
    if first && system::startup(Some(true)) {
        panel.startup = true;
        system::write("txt", &level.to_string());
    }
    panel.auto_update = system::auto_update();

    let handle = hwnd.0 as isize;
    let engine = module().and_then(|m| {
        Engine::start(m, level, source, Box::new(move || post(handle, WM_ENGINE))).ok()
    });
    if engine.is_none() {
        panel.status = Status::AudioUnavailable;
    }

    let icon = Bitmap::new(48, 60);
    art::logo(&icon.graphics(), Rect::new(6, 0, 36, 48), 0.0, 0.0);
    let download = Arc::new(AtomicI32::new(-1));
    let package: Arc<Mutex<Option<Vec<u8>>>> = Arc::default();
    APP.with(|app| {
        *app.borrow_mut() = Some(App {
            hwnd,
            panel,
            shared: engine.as_ref().map(|e| e.shared.clone()),
            icon,
            tray_icon: tray_icon(),
            menu: None,
            picker_hwnd: picker,
            drag: Drag::default(),
            pressed: Hit::None,
            wheel: 0,
            positioned: false,
            motion: None,
            transition: None,
            player: None,
            clip_deadline: None,
            sampled: Instant::now(),
            clock: Instant::now(),
            download: download.clone(),
            update: package.clone(),
            install_hidden: None,
            previous_level: if level > 0 { level } else { 100 },
            closed_picker: None,
        });
    });
    let add = || {
        APP.with(|app| {
            if let Some(app) = app.borrow().as_ref() {
                // SAFETY: structure complète.
                unsafe {
                    let _ = Shell_NotifyIconW(NIM_ADD, &app.tray_data());
                }
            }
        })
    };
    add();
    watch(hwnd, show, WM_SHOW);
    watch(hwnd, quit, WM_QUIT_APP);

    let stop_updates = Arc::new(AtomicBool::new(false));
    {
        let (stop, download, package) = (stop_updates.clone(), download.clone(), package.clone());
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(20));
            while !stop.load(Ordering::SeqCst) {
                let found = update::fetch(|percent| {
                    download.store(percent, Ordering::SeqCst);
                    post(handle, WM_UPDATE);
                });
                if let Some(hash) = found {
                    *package.lock().unwrap_or_else(|e| e.into_inner()) = Some(hash);
                    post(handle, WM_INSTALL);
                    return;
                }
                download.store(-1, Ordering::SeqCst);
                post(handle, WM_UPDATE);
                std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
            }
        });
    }

    if !silent {
        APP.with(|app| {
            if let Some(app) = app.borrow_mut().as_mut() {
                app.restore();
            }
        });
    }
    // SAFETY: boucle de messages standard.
    unsafe {
        let restarted = RegisterWindowMessageW(w!("TaskbarCreated"));
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            // Tout se fait à la souris : les touches sont ignorées.
            if (0x100..=0x109).contains(&message.message) {
                continue;
            }
            if message.message == restarted {
                add();
            }
            DispatchMessageW(&message);
        }
    }

    stop_updates.store(true, Ordering::SeqCst);
    let state = APP.with(|app| app.borrow_mut().take());
    let mut install = None;
    if let Some(mut app) = state {
        // SAFETY: structure complète.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &app.tray_data());
        }
        app.save_level();
        app.clear_clip();
        let hash = app.update.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let (Some(hidden), Some(hash)) = (app.install_hidden, hash) {
            install = Some((hash, hidden, app.panel.language.code()));
        }
    }
    // Le micro virtuel est fermé avant de remplacer les fichiers.
    drop(engine);
    // SAFETY: libère l'instance unique pour la nouvelle version.
    unsafe {
        let _ = CloseHandle(single);
    }
    if let Some((hash, hidden, language)) = install {
        update::install(&hash, hidden, language);
    }
}
