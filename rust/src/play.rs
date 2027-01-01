//! Réécoute de l'essai vocal sur la sortie par défaut (ListenWindow.cs).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows::core::BSTR;
use windows::Win32::Devices::FunctionDiscovery::{PKEY_DeviceInterface_FriendlyName, PKEY_Device_FriendlyName};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};

/// Lecture en cours ; l'arrêter ou la lâcher coupe le son.
pub struct Player {
    stop: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
}

impl Player {
    pub fn start(samples: Vec<f32>) -> Self {
        let player = Self { stop: Arc::default(), done: Arc::default(), failed: Arc::default() };
        let (stop, done, failed) = (player.stop.clone(), player.done.clone(), player.failed.clone());
        std::thread::spawn(move || {
            // SAFETY: COM initialisé et libéré sur ce fil.
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                if render(&samples, &stop).is_err() {
                    failed.store(true, Ordering::SeqCst);
                }
                CoUninitialize();
            }
            done.store(true, Ordering::SeqCst);
        });
        player
    }
    pub fn done(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// # Safety
/// COM doit être initialisé sur le fil courant.
unsafe fn render(samples: &[f32], stop: &AtomicBool) -> Result<(), ()> {
    let fail = |_| ();
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(fail)?;
    let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia).map_err(fail)?;
    let store = device.OpenPropertyStore(STGM_READ).map_err(fail)?;
    let text = |key| store.GetValue(key).and_then(|v| BSTR::try_from(&v)).map(|s| s.to_string().to_lowercase()).unwrap_or_default();
    let (label, interface) = (text(&PKEY_Device_FriendlyName), text(&PKEY_DeviceInterface_FriendlyName));
    // Jamais vers un câble virtuel : seulement la vraie sortie, ou VoiceMeeter.
    let mixer = interface.starts_with("vb-audio voicemeeter ");
    let cable = interface == "micfilter" || interface == "vb-audio virtual cable" || label.contains("(vb-audio virtual cable)");
    if cable || !mixer && (label.contains("voicemeeter") || label.contains("vb-audio")) {
        return Err(());
    }
    let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(fail)?;
    let format = WAVEFORMATEX {
        wFormatTag: 3,
        nChannels: 2,
        nSamplesPerSec: 48000,
        nAvgBytesPerSec: 48000 * 8,
        nBlockAlign: 8,
        wBitsPerSample: 32,
        cbSize: 0,
    };
    client
        .Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            500_000,
            0,
            &format,
            None,
        )
        .map_err(fail)?;
    let output: IAudioRenderClient = client.GetService().map_err(fail)?;
    let size = client.GetBufferSize().map_err(fail)?;
    let mut position = 0;
    client.Start().map_err(fail)?;
    while !stop.load(Ordering::SeqCst) {
        let padding = client.GetCurrentPadding().map_err(fail)?;
        if position >= samples.len() {
            if padding == 0 {
                break;
            }
        } else {
            let frames = ((size - padding) as usize).min(samples.len() - position);
            if frames > 0 {
                let data = output.GetBuffer(frames as u32).map_err(fail)?;
                // SAFETY: Windows fournit `frames` trames stéréo flottantes.
                let out = std::slice::from_raw_parts_mut(data as *mut f32, frames * 2);
                for pair in out.chunks_exact_mut(2) {
                    let value = samples[position];
                    // Mêmes fondus courts aux bords pour les deux pistes.
                    let fade = position.min(samples.len() - 1 - position).min(240) as f32 / 240.0;
                    let v = if value.is_finite() { value.clamp(-1.0, 1.0) * fade } else { 0.0 };
                    pair.fill(v);
                    position += 1;
                }
                output.ReleaseBuffer(frames as u32, 0).map_err(fail)?;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    client.Stop().map_err(fail)
}
