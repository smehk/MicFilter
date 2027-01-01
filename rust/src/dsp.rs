//! Traitement du son, repris de src/Engine.cs, Adaptive.cs et LevelMeter.cs.
//! L'ordre des calculs (f32 ou f64) est celui du C#, pour une sortie identique.

use std::ffi::c_void;
use std::path::Path;
use std::ptr;

/// Même retard avec ou sans filtre : 30 ms à 48 kHz.
pub const ALIGNMENT: usize = 1440;
const BLOCK: usize = 8192;
const FRAME: usize = 480;

#[repr(C)]
struct AEffect {
    magic: i32,
    dispatcher: Option<unsafe extern "system" fn(*mut AEffect, i32, i32, isize, *mut c_void, f32) -> isize>,
    process_old: *const c_void,
    set_parameter: Option<unsafe extern "system" fn(*mut AEffect, i32, f32)>,
    get_parameter: *const c_void,
    num_programs: i32,
    num_params: i32,
    num_inputs: i32,
    num_outputs: i32,
    flags: i32,
    reserved: [usize; 2],
    initial_delay: i32,
    real_qualities: i32,
    off_qualities: i32,
    io_ratio: f32,
    object: *mut c_void,
    user: *mut c_void,
    unique_id: i32,
    version: i32,
    process_replacing: Option<unsafe extern "system" fn(*mut AEffect, *const *const f32, *const *mut f32, i32)>,
}

type HostCallback = unsafe extern "system" fn(*mut AEffect, i32, i32, isize, *mut c_void, f32) -> isize;

unsafe extern "system" fn host(_: *mut AEffect, op: i32, _: i32, _: isize, _: *mut c_void, _: f32) -> isize {
    match op {
        1 => 2400,
        16 => 48000,
        17 => BLOCK as isize,
        _ => 0,
    }
}

/// Le module RNNoise. Il reste chargé tant que le programme tourne.
pub struct Module {
    main: unsafe extern "system" fn(HostCallback) -> *mut AEffect,
    _library: libloading::Library,
}

impl Module {
    pub fn load(path: &Path) -> Result<Self, String> {
        // SAFETY: la DLL livrée avec l'application ; VSTPluginMain a la signature VST 2.4.
        unsafe {
            let library = libloading::Library::new(path).map_err(|e| e.to_string())?;
            let main = *library
                .get::<unsafe extern "system" fn(HostCallback) -> *mut AEffect>(b"VSTPluginMain\0")
                .map_err(|e| e.to_string())?;
            Ok(Self { main, _library: library })
        }
    }
}

/// Une instance du filtre, neuve pour chaque session de capture.
struct Effect<'m> {
    fx: *mut AEffect,
    _module: &'m Module,
}

impl<'m> Effect<'m> {
    fn new(module: &'m Module) -> Result<Self, String> {
        // SAFETY: le pointeur rendu par le module est vérifié avant tout usage.
        unsafe {
            let fx = (module.main)(host);
            if fx.is_null()
                || (*fx).magic != 0x5673_7450
                || (*fx).num_params < 4
                || (*fx).num_inputs != 2
                || (*fx).num_outputs != 2
                || (*fx).process_replacing.is_none()
                || (*fx).dispatcher.is_none()
                || (*fx).set_parameter.is_none()
            {
                return Err("VST incompatible".into());
            }
            let effect = Self { fx, _module: module };
            effect.dispatch(0, 0, 0.0);
            effect.dispatch(10, 0, 48000.0);
            effect.dispatch(11, BLOCK as isize, 0.0);
            effect.dispatch(12, 1, 0.0);
            effect.dispatch(71, 0, 0.0);
            Ok(effect)
        }
    }

    fn dispatch(&self, op: i32, value: isize, opt: f32) {
        // SAFETY: fx est valide de new() à drop() ; le dispatcher a été vérifié.
        unsafe {
            if let Some(f) = (*self.fx).dispatcher {
                f(self.fx, op, 0, value, ptr::null_mut(), opt);
            }
        }
    }

    fn param(&self, index: i32, value: f32) {
        // SAFETY: idem.
        unsafe {
            if let Some(f) = (*self.fx).set_parameter {
                f(self.fx, index, value);
            }
        }
    }

    /// Une entrée mono envoyée sur les deux canaux, deux sorties.
    fn process(&self, input: &[f32], left: &mut [f32], right: &mut [f32]) {
        assert!(left.len() >= input.len() && right.len() >= input.len());
        let inputs = [input.as_ptr(), input.as_ptr()];
        let outputs = [left.as_mut_ptr(), right.as_mut_ptr()];
        // SAFETY: les longueurs sont vérifiées au-dessus.
        unsafe {
            if let Some(f) = (*self.fx).process_replacing {
                f(self.fx, inputs.as_ptr(), outputs.as_ptr(), input.len() as i32);
            }
        }
    }
}

impl Drop for Effect<'_> {
    fn drop(&mut self) {
        self.dispatch(72, 0, 0.0);
        self.dispatch(12, 0, 0.0);
        self.dispatch(1, 0, 0.0);
    }
}

/// Expérimental : n'ajuste que la détection de voix, jamais le volume d'entrée.
struct Adaptive {
    remaining: usize,
    energy: f64,
    peak: f64,
    floor: f64,
    consecutive: i32,
    hang: i32,
    sensitive: bool,
}

impl Adaptive {
    fn new() -> Self {
        Self { remaining: FRAME, energy: 0.0, peak: 0.0, floor: 0.0, consecutive: 0, hang: 0, sensitive: false }
    }

    fn observe(&mut self, samples: &[f32], effect: &Effect) {
        for &value in samples {
            let square = value as f64 * value as f64;
            self.energy += square;
            self.peak = self.peak.max(square);
        }
        self.remaining -= samples.len();
        if self.remaining != 0 {
            return;
        }
        let mut power = self.energy / FRAME as f64;
        if !power.is_finite() {
            power = 0.0;
        }
        if self.floor == 0.0 {
            self.floor = power.max(1e-10);
        }
        self.floor += (power - self.floor) * if power < self.floor { 0.35 } else { 0.003 };
        let quiet_voice = power > (2.0 * self.floor).max(1e-8)
            && power < 0.0004
            && self.peak > 3.0 * power
            && self.peak < 25.0 * power;
        self.consecutive = if quiet_voice { (self.consecutive + 1).min(2) } else { 0 };
        self.hang = if self.consecutive == 2 { 10 } else { (self.hang - 1).max(0) };
        if power >= 0.0004 || self.peak > 40.0 * power {
            self.hang = 0;
        }
        if self.sensitive != (self.hang > 0) {
            self.sensitive = self.hang > 0;
            effect.param(0, if self.sensitive { 0.25 } else { 0.50 });
        }
        self.energy = 0.0;
        self.peak = 0.0;
        self.remaining = FRAME;
    }
}

#[derive(Clone, Copy)]
pub struct Options {
    pub legacy: bool,
    pub adaptive: bool,
    pub enhance: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { legacy: false, adaptive: false, enhance: true }
    }
}

impl Options {
    /// Les mêmes variables d'environnement que la version C#.
    pub fn from_env() -> Self {
        let on = |name: &str| std::env::var(name).is_ok_and(|v| v == "1");
        let legacy = on("RNNOISE_LEGACY_DSP");
        Self { legacy, adaptive: on("RNNOISE_ADAPTIVE"), enhance: !on("MICFILTER_DSP_160") }
    }
}

#[derive(Clone, Copy)]
pub struct Format {
    pub rate: u32,
    pub channels: u16,
    /// 32 = flottant, 16 = entier.
    pub bits: u16,
}

pub struct Pipe<'m> {
    effect: Effect<'m>,
    options: Options,
    adaptive: Option<Adaptive>,
    applied: f32,
    dry: Box<[f32; ALIGNMENT]>,
    head: usize,
    warmup: usize,
    attenuation: f32,
    x: Vec<f32>,
    y: Vec<f32>,
    z: Vec<f32>,
    pos: f64,
    prev: f32,
    /// Quand il est présent, reçoit le son brut et filtré (essai vocal).
    pub tap: Option<(Vec<f32>, Vec<f32>)>,
}

impl<'m> Pipe<'m> {
    /// `level` : réduction du bruit, de 0 à 100.
    pub fn new(module: &'m Module, level: i32, options: Options) -> Result<Self, String> {
        let effect = Effect::new(module)?;
        effect.param(0, if options.legacy { 0.68 } else { 0.95 });
        let applied = level as f32;
        effect.param(3, applied / 100.0);
        Ok(Self {
            effect,
            options,
            adaptive: (options.adaptive && !options.legacy).then(Adaptive::new),
            applied,
            dry: Box::new([0.0; ALIGNMENT]),
            head: 0,
            warmup: 0,
            attenuation: 0.0,
            x: vec![0.0; BLOCK],
            y: vec![0.0; BLOCK],
            z: vec![0.0; BLOCK],
            pos: 0.0,
            prev: 0.0,
            tap: None,
        })
    }

    /// Ajoute à `out` du son stéréo 48 kHz (les deux canaux identiques).
    pub fn feed(&mut self, data: &[u8], format: Format, level: i32, out: &mut Vec<f32>) {
        if !self.options.legacy && format.bits == 32 && format.rate == 48000 && format.channels == 1 {
            let mut n = 0;
            for sample in data.chunks_exact(4) {
                self.x[n] = f32::from_le_bytes([sample[0], sample[1], sample[2], sample[3]]);
                n += 1;
                if n == BLOCK {
                    self.push(n, level, out);
                    n = 0;
                }
            }
            if n > 0 {
                self.push(n, level, out);
            }
            return;
        }
        let align = format.channels as usize * format.bits as usize / 8;
        if align == 0 {
            return;
        }
        let step = format.rate as f64 / 48000.0;
        let mut n = 0;
        for frame in data.chunks_exact(align) {
            let sample = if format.bits == 32 {
                f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]])
            } else {
                i16::from_le_bytes([frame[0], frame[1]]) as f32 / 32768.0
            };
            while self.pos < 1.0 {
                self.x[n] = self.prev + (sample - self.prev) * self.pos as f32;
                n += 1;
                self.pos += step;
                if n == BLOCK {
                    self.push(n, level, out);
                    n = 0;
                }
            }
            self.prev = sample;
            self.pos -= 1.0;
        }
        if n > 0 {
            self.push(n, level, out);
        }
    }

    fn push(&mut self, n: usize, target: i32, out: &mut Vec<f32>) {
        // Palier de 20 points en 20 ms, quelle que soit la taille des paquets.
        if target == 0 {
            if self.applied != 0.0 {
                self.applied = 0.0;
                self.effect.param(3, 0.0);
            }
            self.warmup = ALIGNMENT;
            self.attenuation = 0.0;
        }
        let mut offset = 0;
        while offset < n && target != 0 {
            let mut count = n - offset;
            if let Some(a) = &self.adaptive {
                count = count.min(a.remaining);
            }
            if self.warmup > 0 {
                count = count.min(self.warmup);
            } else if target as f32 != self.applied {
                if !self.options.legacy {
                    count = count.min(96);
                }
                let step = if self.options.legacy { 10.0 } else { count as f32 / 48.0 };
                self.applied += (target as f32 - self.applied).clamp(-step, step);
                self.effect.param(3, self.applied / 100.0);
            }
            if let Some(a) = &mut self.adaptive {
                a.observe(&self.x[offset..offset + count], &self.effect);
            }
            self.effect.process(
                &self.x[offset..offset + count],
                &mut self.y[offset..offset + count],
                &mut self.z[offset..offset + count],
            );
            // L'historique d'avant le contournement est jeté pendant qu'il se remplit.
            if self.warmup > 0 {
                self.read_dry(offset, count);
                self.warmup -= count;
            } else if self.options.enhance && !self.options.legacy {
                self.reduce_residual(offset, count);
            } else {
                self.remember_dry(offset, count);
            }
            offset += count;
        }
        if target == 0 {
            self.read_dry(0, n);
        }
        if let Some((dry, wet)) = &mut self.tap {
            dry.extend_from_slice(&self.x[..n]);
            wet.extend_from_slice(&self.y[..n]);
        }
        out.reserve(n * 2);
        for &v in &self.y[..n] {
            let v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
            out.extend_from_slice(&[v, v]);
        }
    }

    fn read_dry(&mut self, start: usize, count: usize) {
        for i in start..start + count {
            self.y[i] = self.dry[self.head];
            self.dry[self.head] = self.x[i];
            self.head = (self.head + 1) % ALIGNMENT;
        }
    }

    // N'insiste que là où RNNoise a déjà retiré presque tout le signal.
    fn reduce_residual(&mut self, mut start: usize, mut count: usize) {
        let mix = self.applied * 0.01;
        while count > 0 {
            let part = count.min(96).min(ALIGNMENT - self.head);
            let (mut raw, mut filtered_power) = (0.0f64, 0.0f64);
            for i in 0..part {
                let dry = self.dry[self.head + i];
                let filtered = self.y[start + i] - (1.0 - mix) * dry;
                raw += (dry * dry) as f64;
                filtered_power += (filtered * filtered) as f64;
                self.dry[self.head + i] = self.x[start + i];
            }
            let reference = raw * mix as f64 * mix as f64;
            let confidence = if reference > 1e-14 && filtered_power.is_finite() {
                ((0.45 - filtered_power / reference) / 0.25).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            let target = 0.15f32 * mix * confidence;
            let step = ((target - self.attenuation) / part as f32).clamp(-0.15 / 96.0, 0.15 / 480.0);
            for i in 0..part {
                self.attenuation += step;
                self.y[start + i] *= 1.0 - self.attenuation;
            }
            self.head = (self.head + part) % ALIGNMENT;
            start += part;
            count -= part;
        }
    }

    fn remember_dry(&mut self, mut start: usize, mut count: usize) {
        while count > 0 {
            let part = count.min(ALIGNMENT - self.head);
            self.dry[self.head..self.head + part].copy_from_slice(&self.x[start..start + part]);
            self.head = (self.head + part) % ALIGNMENT;
            start += part;
            count -= part;
        }
    }
}

/// Crête de sortie, arrondie comme le PCM16 du micro virtuel.
pub fn peak(stereo: &[f32]) -> f32 {
    let (mut low, mut high) = (0.0f32, 0.0f32);
    for &v in stereo.iter().step_by(2) {
        low = low.min(v);
        high = high.max(v);
    }
    let value = ((-low * 32768.0).round_ties_even() as i32)
        .max(((high * 32768.0).round_ties_even() as i32).min(32767));
    value as f32 / 32768.0
}

/// Plancher visuel seulement : ne coupe jamais le micro.
pub fn scale(peak: f32) -> f32 {
    if peak <= 0.001 {
        0.0
    } else {
        (1.0 + peak.log10() / 3.0).clamp(0.0, 1.0)
    }
}
