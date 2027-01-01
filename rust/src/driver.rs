//! Pilote usbip-win2 (ABI v0.9.8.1) : attache le micro virtuel, sans attache persistante.
//! Repris de WindowsController.cs et LocalPeer.cs.

use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::io;
use std::net::TcpStream;
use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW, CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CR_SUCCESS,
};
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, TCP_TABLE_OWNER_PID_ALL};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::System::IO::DeviceIoControl;

const INTERFACE: GUID = GUID::from_u128(0xB4030C06_DC5F_4FCC_87EB_E5515A0935C0);
const DRIVERS: [(&str, &str); 2] = [
    ("usbip2_ude", "ABD4FC43DCE40E027E4ACC884CBFE92433E026206F6565C5EE5284A39441169A"),
    ("usbip2_filter", "B93A5FC3C23D56F9B49634742374E32F269E53F764CAA2D5FCB43E3259F7ECED"),
];

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn verify(name: &str, expected: &str) -> Result<(), String> {
    let key = wide(&format!("SYSTEM\\CurrentControlSet\\Services\\{name}"));
    let value = wide("ImagePath");
    let mut buffer = [0u16; 1024];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: tampon et taille cohérents, chaînes terminées par zéro.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        )
    };
    if status.is_err() {
        return Err(format!("Pilote absent : {name}"));
    }
    let path = String::from_utf16_lossy(&buffer[..(size as usize / 2).saturating_sub(1)]);
    let windows = std::env::var("SystemRoot").map_err(|e| e.to_string())?;
    let lower = path.to_ascii_lowercase();
    let path = if lower.starts_with("\\systemroot\\") {
        format!("{windows}\\{}", &path[12..])
    } else if let Some(rest) = path.strip_prefix("\\??\\") {
        rest.to_string()
    } else if std::path::Path::new(&path).has_root() {
        path
    } else {
        format!("{windows}\\{path}")
    };
    let lower = path.to_ascii_lowercase();
    if !lower.ends_with(&format!("\\{name}.sys"))
        || !lower.starts_with(&format!("{}\\system32\\", windows.to_ascii_lowercase()))
        || lower.contains("\\..")
    {
        return Err("Unexpected driver path".into());
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let hash: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02X}")).collect();
    if hash != expected {
        return Err("Unexpected driver version".into());
    }
    Ok(())
}

pub struct Controller {
    handle: HANDLE,
    port: i32,
}

impl Controller {
    pub fn open() -> Result<Self, String> {
        for (name, hash) in DRIVERS {
            verify(name, hash)?;
        }
        let mut size = 0u32;
        // SAFETY: appels cfgmgr32 avec un tampon de la taille annoncée.
        let names = unsafe {
            if CM_Get_Device_Interface_List_SizeW(&mut size, &INTERFACE, None, CM_GET_DEVICE_INTERFACE_LIST_PRESENT)
                != CR_SUCCESS
                || size <= 1
                || size > 65536
            {
                return Err("Contrôleur usbip-win2 absent".into());
            }
            let mut names = vec![0u16; size as usize];
            if CM_Get_Device_Interface_ListW(&INTERFACE, None, &mut names, CM_GET_DEVICE_INTERFACE_LIST_PRESENT)
                != CR_SUCCESS
            {
                return Err("Inventaire USB".into());
            }
            names
        };
        let paths: Vec<&[u16]> = names.split(|&c| c == 0).filter(|p| !p.is_empty()).collect();
        let [path] = paths[..] else {
            return Err("Contrôleur ambigu".into());
        };
        let path: Vec<u16> = path.iter().copied().chain([0]).collect();
        // SAFETY: chemin terminé par zéro ; la poignée est fermée dans drop().
        let handle = unsafe {
            CreateFileW(
                PCWSTR(path.as_ptr()),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .map_err(|e| e.to_string())?;
        Ok(Self { handle, port: 0 })
    }

    fn ioctl(&self, code: u32, input: &[u8], output: &mut [u8]) -> Result<usize, String> {
        let mut used = 0u32;
        // SAFETY: les longueurs passées sont celles des tampons.
        unsafe {
            DeviceIoControl(
                self.handle,
                code,
                Some(input.as_ptr() as *const c_void),
                input.len() as u32,
                Some(output.as_mut_ptr() as *mut c_void),
                output.len() as u32,
                Some(&mut used),
                None,
            )
        }
        .map_err(|e| format!("Attachement USB/IP : {e}"))?;
        Ok(used as usize)
    }

    pub fn attach(&mut self, bus: &str, port: u16) -> Result<(), String> {
        if self.port != 0 {
            return Err("Already attached".into());
        }
        let mut output = [0u8; 8];
        let used = self.ioctl(0x22e018, &request(bus, port), &mut output)?;
        let value = i32::from_le_bytes([output[4], output[5], output[6], output[7]]);
        if used != 8 || value <= 0 {
            return Err("Réponse USB/IP invalide".into());
        }
        self.port = value;
        Ok(())
    }
}

/// 4 octets de base, 1100 d'adresse alignée, 16 de numéro de série, 1 booléen et 3 de bourrage.
fn request(bus: &str, port: u16) -> Vec<u8> {
    let mut out = vec![0u8; 1124];
    out[..4].copy_from_slice(&1124u32.to_le_bytes());
    let mut put = |at: usize, max: usize, s: &str| {
        let n = s.len().min(max);
        out[at..at + n].copy_from_slice(&s.as_bytes()[..n]);
    };
    put(12, 31, bus);
    put(44, 31, &port.to_string());
    put(76, 1024, "127.0.0.1");
    out
}

impl Drop for Controller {
    fn drop(&mut self) {
        if self.port > 0 {
            let mut input = [0u8; 8];
            input[..4].copy_from_slice(&8u32.to_le_bytes());
            input[4..].copy_from_slice(&self.port.to_le_bytes());
            let _ = self.ioctl(0x22e004, &input, &mut []);
        }
        // SAFETY: poignée ouverte par open(), fermée une seule fois.
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

/// N'accepte que le noyau Windows (PID 4), connecté en boucle locale.
pub fn system_peer_only(client: &TcpStream) -> io::Result<()> {
    match owner(client)? {
        4 => Ok(()),
        other => Err(io::Error::other(format!("Unexpected USB/IP peer: {other}"))),
    }
}

fn owner(client: &TcpStream) -> io::Result<u32> {
    let (peer, local) = (client.peer_addr()?, client.local_addr()?);
    if !peer.ip().is_loopback() || !local.ip().is_loopback() {
        return Err(io::Error::other("Non-local USB transport"));
    }
    let loopback = u32::from_le_bytes([127, 0, 0, 1]);
    let network_port = |v: u32| u16::from_be_bytes([v as u8, (v >> 8) as u8]);
    let mut size = 0u32;
    let mut table: Vec<u32> = Vec::new();
    for _ in 0..4 {
        let pointer = (!table.is_empty()).then(|| table.as_mut_ptr() as *mut c_void);
        // SAFETY: le tampon a au moins `size` octets quand il est fourni.
        let error = unsafe { GetExtendedTcpTable(pointer, &mut size, false, 2, TCP_TABLE_OWNER_PID_ALL, 0) };
        if error == 122 && size > 0 && size < 16 * 1024 * 1024 {
            table = vec![0; (size as usize).div_ceil(4)];
            continue;
        }
        if error != 0 || table.is_empty() {
            break;
        }
        // Lignes : état, adresse locale, port local, adresse distante, port distant, PID.
        for row in table[1..].chunks_exact(6).take(table[0] as usize) {
            if row[0] == 5
                && network_port(row[2]) == peer.port()
                && network_port(row[4]) == local.port()
                && row[1] == loopback
                && row[3] == loopback
            {
                return Ok(row[5]);
            }
        }
        break;
    }
    Err(io::Error::other("USB client unavailable"))
}
