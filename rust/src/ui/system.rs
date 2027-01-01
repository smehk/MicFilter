//! Réglages, registre et langue (mêmes emplacements que la version C#).

use super::data::LABELS;
use super::gdi::wide;
use std::ffi::c_void;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::System::Registry::*;

const PREFERENCES: &str = r"Software\MicFilter";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Stable d'une version à l'autre, quel que soit le nom commercial.
pub const ID: &str = "Hushfin";

pub fn registry_text(key: &str, name: &str) -> Option<String> {
    let (key, name) = (wide(key), wide(name));
    let mut buffer = [0u16; 2048];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: tampon et taille cohérents, chaînes terminées par zéro.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        )
    };
    status.is_ok().then(|| String::from_utf16_lossy(&buffer[..(size as usize / 2).saturating_sub(1)]))
}

fn registry_number(key: &str, name: &str) -> Option<u32> {
    let (key, name) = (wide(key), wide(name));
    let mut value = 0u32;
    let mut size = 4u32;
    // SAFETY: un DWORD de 4 octets.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut c_void),
            Some(&mut size),
        )
    };
    status.is_ok().then_some(value)
}

fn registry_set(key: &str, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> bool {
    let (key, name) = (wide(key), wide(name));
    // SAFETY: données de la longueur annoncée.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            kind.0,
            Some(data.as_ptr() as *const c_void),
            data.len() as u32,
        )
        .is_ok()
    }
}

pub fn preference(name: &str) -> Option<String> {
    registry_text(PREFERENCES, name)
}

pub fn set_preference(name: &str, value: &str) -> bool {
    let bytes: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
    registry_set(PREFERENCES, name, REG_SZ, &bytes)
}

pub fn auto_update() -> bool {
    registry_number(PREFERENCES, "AutoUpdate").unwrap_or(1) == 1
}

pub fn set_auto_update(on: bool) {
    registry_set(PREFERENCES, "AutoUpdate", REG_DWORD, &(on as u32).to_le_bytes());
}

fn command() -> String {
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
    format!("\"{exe}\" --tray")
}

/// Démarrage avec Windows : `None` lit l'état, `Some` le change. Rend l'état obtenu.
pub fn startup(on: Option<bool>) -> bool {
    match on {
        Some(true) => {
            let bytes: Vec<u8> = wide(&command()).iter().flat_map(|c| c.to_le_bytes()).collect();
            registry_set(RUN, ID, REG_SZ, &bytes);
        }
        Some(false) if registry_text(RUN, ID) == Some(command()) => {
            let (key, name) = (wide(RUN), wide(ID));
            // SAFETY: chaînes terminées par zéro.
            unsafe {
                let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()));
            }
        }
        _ => {}
    }
    let enabled = registry_text(RUN, ID) == Some(command());
    if on == Some(enabled) {
        write("startup", if enabled { "1" } else { "0" });
    }
    enabled
}

fn file(extension: &str) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    base.join(ID).join("niveau").with_extension(extension)
}

pub fn exists(extension: &str) -> bool {
    file(extension).exists()
}

pub fn read(extension: &str) -> Option<String> {
    std::fs::read_to_string(file(extension)).ok()
}

/// Écriture atomique : fichier temporaire puis remplacement.
pub fn write(extension: &str, value: &str) -> bool {
    let path = file(extension);
    let temp = path.with_extension(format!("{extension}.tmp"));
    path.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok())
        && std::fs::write(&temp, value).is_ok()
        && std::fs::rename(&temp, &path).is_ok()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Language(pub usize);

impl Language {
    pub fn code(self) -> &'static str {
        LABELS[self.0].0
    }

    pub fn from_code(code: &str) -> Self {
        let find = |c: &str| LABELS.iter().position(|(k, _)| *k == c);
        Self(find(code).or_else(|| find("en")).unwrap_or(0))
    }

    /// Le choix enregistré, sinon la langue de Windows.
    pub fn load() -> Self {
        let code = preference("Language").unwrap_or_else(|| {
            let mut name = [0u16; 85];
            // SAFETY: tampon de la taille maximale d'un nom de paramètres régionaux.
            unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
            String::from_utf16_lossy(&name[..2])
        });
        Self::from_code(&code)
    }

    pub fn text(self, id: usize) -> &'static str {
        LABELS[self.0].1.split('|').nth(id).unwrap_or("")
    }

    /// Choisit parmi fr, de, es, it, pt, tr, puis l'anglais.
    pub fn pick(self, options: [&'static str; 7]) -> &'static str {
        const ORDER: [&str; 6] = ["fr", "de", "es", "it", "pt", "tr"];
        options[ORDER.iter().position(|c| *c == self.code()).unwrap_or(6)]
    }
}
