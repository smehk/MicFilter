//! Mise à jour automatique (Updates.cs) : manifeste signé, paquet vérifié, puis installation.

use crate::ui::gdi::wide;
use crate::ui::system;
use base64::Engine as _;
use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RNNoise4_is1";
const PUBLIC_KEY: &str = "MIIBojANBgkqhkiG9w0BAQEFAAOCAY8AMIIBigKCAYEAw0bST53hGlPJ96995s9Gk7uUf+mr47PicynQx6thl0iEczqzOh4j6a+lRrULFj8+pSCYFa9qjGqMRtV8zyAyqH1bWL6xggl9tu4hl+S5H3jYf3Qyff/t/3aQOuXzJY0MkSbYd2PYJdwS1YqFKOoaTiGefyLQX+HH7JG6HAXCSO7uNOZEFnRqwBPb4GuIGVdGxroCoIfeyGoaLq3xhZL1xPZHsm1KbdGxG2MRRnINK5BRZ27UGHXkJbwYHRNkqneAtPoX7tvodQ7A3QDMcaHmohVsV3YnkkeYxP4nukACVFOQvdzXnwfeYRjIDmm0lQzQxaY4+vVOCyTlMikPkcSNkvrua+wnhHlCAik0Fa8lyhqF4WdEusIKq7yVcfDlq2n6IdZHzWz5GtRu0QFcKwZ+haLYfitBXZWeathEjbV9Lxn1qx3bs4EQgg8J11bU77NAPBY51wIu1g+s6cYGx7wggmNFNC7wHnwlgJXPVDLt7skua/RgRFhbvsi1Z0CWtKvVAgMBAAE=";
const LIMIT: u64 = 200 * 1024 * 1024;

fn version(text: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = text.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let v: [u32; 3] = parts.try_into().ok()?;
    (format!("{}.{}.{}", v[0], v[1], v[2]) == text).then_some(v)
}

fn current() -> [u32; 3] {
    version(env!("CARGO_PKG_VERSION")).unwrap_or_default()
}

/// `MicFilter.win-x64 x.y.z <sha256> <signature>` : version et empreinte si la signature est bonne.
pub fn verify(manifest: &str) -> Option<([u32; 3], Vec<u8>)> {
    let parts: Vec<&str> = manifest.split(' ').collect();
    let [product, number, hash, signature] = parts[..] else { return None };
    if product != "MicFilter.win-x64" || hash.len() != 64 {
        return None;
    }
    let decode = |s: &str| base64::engine::general_purpose::STANDARD.decode(s.trim()).ok();
    let signed = Sha256::digest(parts[..3].join(" ").as_bytes());
    if !signed_by(&decode(PUBLIC_KEY)?, &signed, &decode(signature)?) {
        return None;
    }
    let bytes = (0..32).map(|i| u8::from_str_radix(&hash[2 * i..2 * i + 2], 16).ok()).collect::<Option<_>>()?;
    Some((version(number)?, bytes))
}

/// RSA-PSS SHA-256, avec un sel de la longueur de l'empreinte comme en .NET.
fn signed_by(key: &[u8], hash: &[u8], signature: &[u8]) -> bool {
    // SAFETY: structure décodée et clé libérées avant de rendre la main.
    unsafe {
        let mut info: *mut CERT_PUBLIC_KEY_INFO = std::ptr::null_mut();
        let mut size = 0u32;
        if CryptDecodeObjectEx(
            X509_ASN_ENCODING,
            X509_PUBLIC_KEY_INFO,
            key,
            CRYPT_DECODE_ALLOC_FLAG,
            None,
            Some(&mut info as *mut _ as *mut c_void),
            &mut size,
        )
        .is_err()
        {
            return false;
        }
        let mut handle = BCRYPT_KEY_HANDLE::default();
        let imported = CryptImportPublicKeyInfoEx2(X509_ASN_ENCODING, info, Default::default(), None, &mut handle);
        LocalFree(HLOCAL(info as *mut c_void));
        if imported.is_err() {
            return false;
        }
        let padding = BCRYPT_PSS_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM, cbSalt: 32 };
        let verified = BCryptVerifySignature(
            handle,
            Some(&padding as *const _ as *const c_void),
            hash,
            signature,
            BCRYPT_PAD_PSS,
        )
        .is_ok();
        let _ = BCryptDestroyKey(handle);
        verified
    }
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: poignée WinHTTP non nulle, fermée une fois.
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

fn check(h: *mut c_void) -> Option<Handle> {
    (!h.is_null()).then(|| Handle(h))
}

/// GET HTTPS ; WinHTTP refuse les redirections vers HTTP.
fn get(host: &str, path: &str, mut on_data: impl FnMut(&[u8], u64) -> bool) -> Option<()> {
    let (host, path) = (wide(host), wide(path));
    // SAFETY: chaînes terminées par zéro ; tampons de la longueur annoncée.
    unsafe {
        let session = check(WinHttpOpen(w!("MicFilter"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        let connection = check(WinHttpConnect(session.0, PCWSTR(host.as_ptr()), 443, 0))?;
        let request = check(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            PCWSTR(path.as_ptr()),
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        let number = |info: u32| {
            let mut value = 0u32;
            let mut size = 4u32;
            WinHttpQueryHeaders(
                request.0,
                info | WINHTTP_QUERY_FLAG_NUMBER,
                None,
                Some(&mut value as *mut u32 as *mut c_void),
                &mut size,
                std::ptr::null_mut(),
            )
            .ok()
            .map(|_| value)
        };
        if number(WINHTTP_QUERY_STATUS_CODE)? != 200 {
            return None;
        }
        let total = number(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as u64;
        let mut buffer = vec![0u8; 65536];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr() as *mut c_void, buffer.len() as u32, &mut read).ok()?;
            if read == 0 {
                return Some(());
            }
            if !on_data(&buffer[..read as usize], total) {
                return None;
            }
        }
    }
}

fn folder() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    base.join("MicFilter").join("Updates")
}

fn matches(path: &Path, expected: &[u8]) -> bool {
    let read = || -> std::io::Result<bool> {
        let mut file = std::fs::File::open(path)?;
        if file.metadata()?.len() > LIMIT {
            return Ok(false);
        }
        let mut hash = Sha256::new();
        let mut buffer = vec![0u8; 65536];
        loop {
            let n = file.read(&mut buffer)?;
            if n == 0 {
                return Ok(hash.finalize().as_slice() == expected);
            }
            hash.update(&buffer[..n]);
        }
    };
    read().unwrap_or(false)
}

/// Seulement pour la copie installée, dans la version que le désinstalleur connaît.
fn installed() -> bool {
    if !system::auto_update() {
        return false;
    }
    let (Some(location), Some(shown), Ok(exe)) = (
        system::registry_text(UNINSTALL, "InstallLocation"),
        system::registry_text(UNINSTALL, "DisplayVersion"),
        std::env::current_exe(),
    ) else {
        return false;
    };
    let expected = Path::new(&location).join("MicFilter.exe");
    expected.is_absolute()
        && expected.to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy())
        && shown == env!("CARGO_PKG_VERSION")
}

/// Télécharge la version plus récente. Rend son empreinte quand elle est prête.
pub fn fetch(progress: impl Fn(i32)) -> Option<Vec<u8>> {
    if !installed() {
        return None;
    }
    let mut manifest = Vec::new();
    get("raw.githubusercontent.com", "/smehk/MicFilter/main/MicFilter.update", |data, _| {
        manifest.extend_from_slice(data);
        manifest.len() <= 2048
    })?;
    let (latest, hash) = verify(std::str::from_utf8(&manifest).ok()?)?;
    let package = folder().join("MicFilter-Setup.exe");
    if latest <= current() {
        let _ = std::fs::remove_file(&package);
        return None;
    }
    std::fs::create_dir_all(folder()).ok()?;
    if package.exists() && matches(&package, &hash) {
        progress(100);
        return Some(hash);
    }
    let partial = package.with_extension("exe.partial");
    let result = (|| {
        let mut file = std::fs::File::create(&partial).ok()?;
        let path = format!("/smehk/MicFilter/releases/download/v{}.{}.{}/MicFilter-Setup.exe", latest[0], latest[1], latest[2]);
        let (mut written, mut size, mut reported) = (0u64, 0u64, 0);
        progress(0);
        get("github.com", &path, |data, total| {
            size = total;
            written += data.len() as u64;
            if !(1_048_576..=LIMIT).contains(&total) || written > total || file.write_all(data).is_err() {
                return false;
            }
            let percent = (written * 100 / total) as i32;
            if percent != reported {
                reported = percent;
                progress(percent);
            }
            true
        })?;
        drop(file);
        (written == size && matches(&partial, &hash) && installed()).then_some(())?;
        std::fs::rename(&partial, &package).ok()?;
        Some(hash.clone())
    })();
    let _ = std::fs::remove_file(&partial);
    result
}

/// Revérifie puis lance l'installateur, écriture et suppression interdites entre les deux.
pub fn install(expected: &[u8], hidden: bool, language: &str) {
    if !installed() {
        return;
    }
    let package = folder().join("MicFilter-Setup.exe");
    // Partage en lecture seule.
    let Ok(_locked) = std::fs::OpenOptions::new().read(true).share_mode(1).open(&package) else { return };
    if !matches(&package, expected) {
        return;
    }
    let restart = if hidden { "tray" } else { "open" };
    let _ = std::process::Command::new(&package)
        .args(["/VERYSILENT", "/MFINLINE=1"])
        .arg(format!("/LANG={language}"))
        .args(["/SUPPRESSMSGBOXES", "/NORESTART", "/NOCLOSEAPPLICATIONS", "/NORESTARTAPPLICATIONS", "/SP-"])
        .arg(format!("/MFRESTART={restart}"))
        .current_dir(folder())
        .spawn();
}

#[cfg(test)]
mod tests {
    #[test]
    fn published_manifest_is_accepted_and_tampering_refused() {
        let manifest = include_str!("../../MicFilter.update");
        let (v, _) = super::verify(manifest).expect("manifeste publié");
        assert_eq!(v, [2, 0, 0]);
        assert!(super::verify(&manifest.replace(" 2.0.0 ", " 999.999.999 ")).is_none());
    }
}
