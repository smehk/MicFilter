//! Périphériques et moteur audio (WASAPI). Repris de Devices.cs, EndpointNames.cs et Engine.cs.

use crate::driver::{self, Controller};
use crate::dsp::{self, Format, Module, Options, Pipe};
use crate::queue::Queue;
use crate::usb;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use windows::core::{implement, BSTR, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_DeviceInterface_FriendlyName, PKEY_Device_FriendlyName};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Threading::{CreateEventW, ResetEvent, SetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

pub const NAME: &str = "MicFilter";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Status {
    #[default]
    Connecting,
    Active,
    DriverMissing,
    MicUnavailable,
    /// Enregistrement d'essai sans micro virtuel.
    LocalTest,
    AudioUnavailable,
}

/// Réveil à remise automatique.
struct Event(HANDLE);

// SAFETY: les événements Windows s'utilisent depuis n'importe quel fil.
unsafe impl Send for Event {}
// SAFETY: idem.
unsafe impl Sync for Event {}

impl Event {
    fn new() -> windows::core::Result<Self> {
        // SAFETY: événement anonyme.
        Ok(Self(unsafe { CreateEventW(None, false, false, None)? }))
    }
    fn set(&self) {
        // SAFETY: poignée valide tant que self existe.
        unsafe {
            let _ = SetEvent(self.0);
        }
    }
    fn reset(&self) {
        // SAFETY: idem.
        unsafe {
            let _ = ResetEvent(self.0);
        }
    }
    fn wait(&self, ms: u32) {
        // SAFETY: idem.
        unsafe {
            WaitForSingleObject(self.0, ms);
        }
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: fermée une seule fois.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Cinq secondes à 48 kHz.
const CLIP: usize = 5 * 48000;

/// Essai vocal : avant et après filtrage, en mémoire seulement.
struct Clip {
    before: Vec<f32>,
    after: Vec<f32>,
    position: usize,
    percent: i32,
    source: String,
}

impl Clip {
    fn ready(&self) -> bool {
        self.position >= CLIP + dsp::ALIGNMENT
    }

    fn append(&mut self, dry: &[f32], wet: &[f32]) {
        let pos = self.position;
        let end = (pos + dry.len()).min(CLIP + dsp::ALIGNMENT);
        if pos < CLIP {
            self.before[pos..end.min(CLIP)].copy_from_slice(&dry[..end.min(CLIP) - pos]);
        }
        // Le filtré des 30 premières millisecondes vient d'avant le clic.
        let from = pos.max(dsp::ALIGNMENT);
        if end > from {
            self.after[from - dsp::ALIGNMENT..end - dsp::ALIGNMENT].copy_from_slice(&wet[from - pos..end - pos]);
        }
        self.position = end;
    }
}

#[derive(Clone, Copy, Default)]
pub struct ClipState {
    pub ready: bool,
    pub seconds: f64,
    pub percent: i32,
}

/// Ce que l'interface lit et règle.
pub struct Shared {
    level: AtomicI32,
    source: Mutex<String>,
    status: Mutex<Status>,
    microphone: Mutex<String>,
    peak: AtomicU32,
    meter: AtomicBool,
    quit: AtomicBool,
    change: Event,
    /// Entrée et micro virtuel utilisés : seuls leurs changements relancent la capture.
    watched: Mutex<Option<(String, String)>>,
    /// Essai vocal en cours ; rien n'est gardé avant le clic.
    clip: Mutex<Option<Clip>>,
    refresh: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    fn report(&self, status: Status) {
        *lock(&self.status) = status;
        (self.refresh)();
    }
    pub fn level(&self) -> i32 {
        self.level.load(Ordering::Relaxed)
    }
    pub fn set_level(&self, level: i32) {
        self.level.store(level.clamp(0, 100), Ordering::Relaxed);
    }
    pub fn source(&self) -> String {
        lock(&self.source).clone()
    }
    /// Vide = micro de communication par défaut.
    pub fn set_source(&self, id: String) {
        *lock(&self.source) = id;
        self.change.set();
    }
    pub fn status(&self) -> Status {
        *lock(&self.status)
    }
    pub fn microphone(&self) -> String {
        lock(&self.microphone).clone()
    }
    pub fn record(&self) {
        *lock(&self.clip) = Some(Clip {
            before: vec![0.0; CLIP],
            after: vec![0.0; CLIP],
            position: 0,
            percent: self.level(),
            source: self.source(),
        });
        if self.status() == Status::DriverMissing {
            self.change.set();
        }
    }
    /// `None` : pas d'essai, ou interrompu.
    pub fn clip(&self) -> Option<ClipState> {
        lock(&self.clip).as_ref().map(|c| ClipState {
            ready: c.ready(),
            seconds: c.position as f64 / 48000.0,
            percent: c.percent,
        })
    }
    /// Copie d'une piste de l'essai terminé.
    pub fn track(&self, filtered: bool) -> Option<Vec<f32>> {
        lock(&self.clip).as_ref().filter(|c| c.ready()).map(|c| if filtered { c.after.clone() } else { c.before.clone() })
    }
    pub fn clear_clip(&self) {
        *lock(&self.clip) = None;
    }
    fn recording(&self) -> bool {
        lock(&self.clip).as_ref().is_some_and(|c| !c.ready())
    }
    /// Reçoit le son du moteur ; l'essai s'arrête si le réglage change.
    fn feed_clip(&self, dry: &[f32], wet: &[f32]) {
        let mut slot = lock(&self.clip);
        let Some(clip) = slot.as_mut().filter(|c| !c.ready()) else { return };
        if clip.percent != self.level() || clip.source != self.source() {
            *slot = None;
        } else {
            clip.append(dry, wet);
        }
    }
    pub fn resume(&self) {
        self.change.set();
    }
    pub fn meter(&self, on: bool) {
        self.peak.store(0, Ordering::Relaxed);
        self.meter.store(on, Ordering::Relaxed);
    }
    /// Crête depuis la dernière lecture.
    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::Relaxed))
    }
}

struct Com;
impl Com {
    fn new() -> windows::core::Result<Self> {
        // SAFETY: équilibré par CoUninitialize dans drop().
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: voir new().
        unsafe { CoUninitialize() };
    }
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    // SAFETY: COM initialisé par l'appelant.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn id_of(device: &IMMDevice) -> windows::core::Result<String> {
    // SAFETY: la chaîne rendue est copiée puis libérée.
    unsafe {
        let raw = device.GetId()?;
        let id = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0 as *const _));
        Ok(id)
    }
}

fn property(device: &IMMDevice, key: &PROPERTYKEY) -> String {
    // SAFETY: le magasin de propriétés vit le temps de la lecture.
    unsafe {
        device
            .OpenPropertyStore(STGM_READ)
            .and_then(|store| store.GetValue(key))
            .and_then(|value| BSTR::try_from(&value))
            .map(|s| s.to_string())
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub struct Endpoint {
    pub id: String,
    pub label: String,
    pub interface: String,
}

impl Endpoint {
    fn virtual_mic(&self) -> bool {
        self.interface.eq_ignore_ascii_case(NAME)
    }
    /// Les câbles virtuels ne peuvent pas servir de source.
    fn allowed(&self) -> bool {
        let label = self.label.to_lowercase();
        !self.interface.eq_ignore_ascii_case("VB-Audio Virtual Cable")
            && !self.virtual_mic()
            && !label.contains("voicemeeter")
            && !label.contains("vb-audio")
    }
}

fn captures(devices: &IMMDeviceEnumerator) -> windows::core::Result<Vec<(Endpoint, IMMDevice)>> {
    // SAFETY: indices compris entre 0 et le compte annoncé.
    unsafe {
        let list = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        let mut out = Vec::new();
        for i in 0..list.GetCount()? {
            let Ok(device) = list.Item(i) else { continue };
            let Ok(id) = id_of(&device) else { continue };
            let endpoint = Endpoint {
                id,
                label: property(&device, &PKEY_Device_FriendlyName),
                interface: property(&device, &PKEY_DeviceInterface_FriendlyName),
            };
            out.push((endpoint, device));
        }
        Ok(out)
    }
}

/// Les micros proposables à l'utilisateur.
pub fn microphones() -> Result<Vec<Endpoint>, String> {
    let _com = Com::new().map_err(|e| e.to_string())?;
    let devices = enumerator().map_err(|e| e.to_string())?;
    let list = captures(&devices).map_err(|e| e.to_string())?;
    Ok(list.into_iter().map(|(e, _)| e).filter(Endpoint::allowed).collect())
}

#[implement(IMMNotificationClient)]
struct Notifications(Arc<Shared>);

impl Notifications_Impl {
    fn device(&self, id: &PCWSTR) {
        // SAFETY: Windows passe une chaîne terminée par zéro.
        let id = unsafe { id.to_string() }.unwrap_or_default();
        let relevant = lock(&self.0.watched).as_ref().is_none_or(|(a, b)| *a == id || *b == id);
        if relevant {
            self.0.change.set();
        } else {
            (self.0.refresh)();
        }
    }
}

impl IMMNotificationClient_Impl for Notifications_Impl {
    fn OnDeviceStateChanged(&self, id: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        self.device(id);
        Ok(())
    }
    fn OnDeviceAdded(&self, id: &PCWSTR) -> windows::core::Result<()> {
        self.device(id);
        Ok(())
    }
    fn OnDeviceRemoved(&self, id: &PCWSTR) -> windows::core::Result<()> {
        self.device(id);
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> windows::core::Result<()> {
        if flow == eCapture && role == eCommunications && lock(&self.0.source).is_empty() {
            self.0.change.set();
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, id: &PCWSTR, key: &PROPERTYKEY) -> windows::core::Result<()> {
        let same = |k: &PROPERTYKEY| k.fmtid == key.fmtid && k.pid == key.pid;
        if same(&PKEY_AudioEngine_DeviceFormat) || same(&PKEY_Device_FriendlyName) || same(&PKEY_DeviceInterface_FriendlyName) {
            self.device(id);
        }
        Ok(())
    }
}

/// Serveur USB et attache au pilote, le temps d'une vie du moteur.
struct Route {
    queue: Queue,
    controller: Option<Controller>,
    stop: usb::Stop,
    pump: Option<JoinHandle<()>>,
}

impl Route {
    fn new(shared: &Arc<Shared>) -> Result<Self, String> {
        let mut controller = Controller::open()?;
        let queue = Queue::default();
        let server = usb::Server::new(queue.clone(), NAME).map_err(|e| e.to_string())?;
        let (bus, port, stop) = (server.bus.clone(), server.port, server.stopper());
        let shared = shared.clone();
        let pump = std::thread::Builder::new()
            .name("usb".into())
            .spawn(move || {
                let _ = server.run(driver::system_peer_only);
                shared.change.set();
            })
            .map_err(|e| e.to_string())?;
        let mut route = Self { queue, controller: None, stop, pump: Some(pump) };
        controller.attach(&bus, port)?;
        route.controller = Some(controller);
        Ok(route)
    }

    fn connected(&self) -> bool {
        self.pump.as_ref().is_some_and(|p| !p.is_finished())
    }
}

impl Drop for Route {
    fn drop(&mut self) {
        // Détacher avant de fermer le serveur.
        self.controller.take();
        self.stop.stop();
        if let Some(pump) = self.pump.take() {
            let _ = pump.join();
        }
        self.queue.clear();
    }
}

/// `local` : sans micro virtuel, le temps d'un essai vocal.
fn stream(shared: &Shared, input: &IMMDevice, module: &Module, route: &Route, local: bool) -> Result<(), String> {
    const RATE: u32 = 48000;
    let format = WAVEFORMATEX {
        wFormatTag: 3, // flottant IEEE
        nChannels: 1,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * 4,
        nBlockAlign: 4,
        wBitsPerSample: 32,
        cbSize: 0,
    };
    let text = |e: windows::core::Error| e.to_string();
    let ready = Event::new().map_err(text)?;
    // SAFETY: interfaces WASAPI utilisées sur le seul fil moteur ; tampons rendus par Windows
    // lus sur la longueur annoncée avant ReleaseBuffer.
    unsafe {
        let client: IAudioClient = input.Activate(CLSCTX_ALL, None).map_err(text)?;
        client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                200_000,
                0,
                &format,
                None,
            )
            .map_err(text)?;
        client.SetEventHandle(ready.0).map_err(text)?;
        let capture: IAudioCaptureClient = client.GetService().map_err(text)?;
        let mut pipe = Pipe::new(module, shared.level(), Options::from_env())?;
        route.queue.clear();
        client.Start().map_err(text)?;

        let mut out = Vec::new();
        let mut silence = Vec::new();
        let mut started = false;
        let result = loop {
            let handles = [shared.change.0, ready.0];
            if local && started && !shared.recording() {
                break Ok(());
            }
            let wait = WaitForMultipleObjects(&handles, false, if started { INFINITE } else { 5000 });
            if wait == WAIT_OBJECT_0 {
                break Ok(());
            }
            if wait == WAIT_TIMEOUT {
                break Err("Aucun paquet audio".to_string());
            }
            if wait.0 != WAIT_OBJECT_0.0 + 1 {
                break Err("Attente audio".to_string());
            }
            let drained: windows::core::Result<()> = (|| {
                while capture.GetNextPacketSize()? > 0 {
                    let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                    capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                    let bytes = frames as usize * 4;
                    let packet: &[u8] = if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                        silence.resize(bytes, 0);
                        &silence
                    } else {
                        std::slice::from_raw_parts(data, bytes)
                    };
                    out.clear();
                    pipe.tap = shared.recording().then(Default::default);
                    pipe.feed(packet, Format { rate: RATE, channels: 1, bits: 32 }, shared.level(), &mut out);
                    capture.ReleaseBuffer(frames)?;
                    if let Some((dry, wet)) = pipe.tap.take() {
                        shared.feed_clip(&dry, &wet);
                    }
                    if shared.meter.load(Ordering::Relaxed) {
                        // Les flottants positifs se comparent comme leurs bits.
                        shared.peak.fetch_max(dsp::peak(&out).to_bits(), Ordering::Relaxed);
                    }
                    if !local {
                        route.queue.push(&out);
                    }
                    if !started && frames > 0 {
                        started = true;
                        shared.report(if local { Status::LocalTest } else { Status::Active });
                    }
                }
                Ok(())
            })();
            if let Err(e) = drained {
                break Err(e.to_string());
            }
        };
        let _ = client.Stop();
        // Un essai interrompu ne garde rien.
        if shared.recording() {
            shared.clear_clip();
        }
        route.queue.clear();
        result
    }
}

fn session(shared: &Shared, devices: &IMMDeviceEnumerator, module: &Module, route: &Route) -> Result<(), String> {
    if !route.connected() {
        return Err("USB disconnected".into());
    }
    let list = captures(devices).map_err(|e| e.to_string())?;
    let mut selected = shared.source();
    if selected.is_empty() {
        // SAFETY: appel COM simple ; absence de micro par défaut = pas de préférence.
        let default = unsafe { devices.GetDefaultAudioEndpoint(eCapture, eCommunications) };
        if let Some(id) = default.ok().and_then(|d| id_of(&d).ok()) {
            if list.iter().any(|(e, _)| e.id == id && e.allowed()) {
                selected = id;
            }
        }
    }
    let input = list.iter().find(|(e, _)| (selected.is_empty() || e.id == selected) && e.allowed());
    let endpoint = list.iter().find(|(e, _)| e.virtual_mic());
    *lock(&shared.watched) = input.zip(endpoint).map(|(a, b)| (a.0.id.clone(), b.0.id.clone()));
    *lock(&shared.microphone) = input.map(|(e, _)| e.label.clone()).unwrap_or_default();
    let local = endpoint.is_none();
    let blocked = match (input, endpoint) {
        (_, None) if !shared.recording() => Some(Status::DriverMissing),
        (None, _) => Some(Status::MicUnavailable),
        _ => None,
    };
    if let Some(status) = blocked {
        shared.report(status);
        shared.change.wait(INFINITE);
        return Ok(());
    }
    match input {
        Some((_, device)) => stream(shared, device, module, route, local),
        None => Ok(()),
    }
}

fn run(shared: &Arc<Shared>, module: &Module) -> Result<(), String> {
    let _com = Com::new().map_err(|e| e.to_string())?;
    let devices = enumerator().map_err(|e| e.to_string())?;
    let route = Route::new(shared)?;
    let watch: IMMNotificationClient = Notifications(shared.clone()).into();
    // SAFETY: désinscrit avant la fin de la fonction.
    unsafe { devices.RegisterEndpointNotificationCallback(&watch) }.map_err(|e| e.to_string())?;
    let mut result = Ok(());
    while result.is_ok() && !shared.quit.load(Ordering::SeqCst) {
        shared.report(Status::Connecting);
        result = session(shared, &devices, module, &route);
    }
    // SAFETY: voir l'inscription.
    unsafe {
        let _ = devices.UnregisterEndpointNotificationCallback(&watch);
    }
    result
}

/// Le moteur tourne sur son fil jusqu'à la destruction.
pub struct Engine {
    pub shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn start(module: Module, level: i32, source: String, refresh: Box<dyn Fn() + Send + Sync>) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            level: AtomicI32::new(level.clamp(0, 100)),
            source: Mutex::new(source),
            status: Mutex::default(),
            microphone: Mutex::default(),
            peak: AtomicU32::new(0),
            meter: AtomicBool::new(false),
            quit: AtomicBool::new(false),
            change: Event::new().map_err(|e| e.to_string())?,
            watched: Mutex::default(),
            clip: Mutex::default(),
            refresh,
        });
        let worker = shared.clone();
        let thread = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
                while !worker.quit.load(Ordering::SeqCst) {
                    if run(&worker, &module).is_err() {
                        worker.report(Status::AudioUnavailable);
                        if !worker.quit.load(Ordering::SeqCst) {
                            worker.change.reset();
                            worker.change.wait(10_000);
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { shared, thread: Some(thread) })
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::SeqCst);
        self.shared.change.set();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
