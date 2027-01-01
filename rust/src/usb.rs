//! Micro virtuel : un micro USB Audio 1.0 servi en USB/IP sur la boucle locale.
//! Repris de src/VirtualDriver/DirectMic/Microphone.cs et DirectServer.cs.

use crate::queue::Queue;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 48 échantillons mono 16 bits par milliseconde.
pub const PACKET: usize = 96;
const DEVICE: [u8; 18] = [18, 1, 16, 1, 0, 0, 0, 64, 255, 255, 2, 202, 1, 0, 1, 2, 3, 1];
const CONFIG: [u8; 100] = [
    9, 2, 100, 0, 2, 1, 0, 128, 50,
    9, 4, 0, 0, 0, 1, 1, 0, 2,
    9, 36, 1, 0, 1, 30, 0, 1, 1,
    12, 36, 2, 1, 1, 2, 0, 1, 0, 0, 0, 2,
    9, 36, 3, 2, 1, 1, 0, 1, 0,
    9, 4, 1, 0, 0, 1, 2, 0, 2,
    9, 4, 1, 1, 1, 1, 2, 0, 2,
    7, 36, 1, 2, 1, 1, 0,
    11, 36, 2, 1, 1, 2, 16, 1, 128, 187, 0,
    9, 5, 129, 13, 96, 0, 1, 0, 0,
    7, 37, 1, 0, 0, 0, 0,
];

struct Microphone {
    source: Queue,
    strings: [Vec<u8>; 4],
    configuration: u8,
    alternate: u8,
    scratch: Vec<f32>,
}

fn string_descriptor(s: &str) -> Vec<u8> {
    let mut out = vec![0, 3];
    out.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
    out[0] = out.len().min(255) as u8;
    out
}

impl Microphone {
    fn new(source: Queue, name: &str) -> Self {
        Self {
            source,
            strings: [
                vec![4, 3, 9, 4],
                string_descriptor(&format!("{name} Lab")),
                string_descriptor(name),
                string_descriptor("MF-DIRECT-001"),
            ],
            configuration: 0,
            alternate: 0,
            scratch: Vec::new(),
        }
    }

    fn active(&self) -> bool {
        self.alternate == 1
    }

    fn reset(&mut self) {
        self.configuration = 0;
        self.alternate = 0;
        self.source.clear();
    }

    /// Réponse à une requête de contrôle ; -32 = refusée.
    fn control(&mut self, request: &[u8], dst: &mut [u8]) -> i32 {
        let word = |i: usize| u16::from_le_bytes([request[i], request[i + 1]]) as usize;
        let (value, index, size) = (word(2), word(4), word(6));
        if size > dst.len() {
            return -32;
        }
        match (request[0], request[1]) {
            (128, 6) => {
                let data: &[u8] = match value {
                    0x100 => &DEVICE,
                    0x200 => &CONFIG,
                    0x300..=0x303 => &self.strings[value - 0x300],
                    _ => return -32,
                };
                let n = size.min(data.len());
                dst[..n].copy_from_slice(&data[..n]);
                n as i32
            }
            (0, 5) if value <= 127 && size == 0 && index == 0 => 0,
            (0, 9) if value <= 1 && size == 0 && index == 0 => {
                self.reset();
                self.configuration = value as u8;
                0
            }
            (128, 8) if size == 1 => {
                dst[0] = self.configuration;
                1
            }
            (1, 11) if self.configuration == 1 && index <= 1 && value <= index && size == 0 => {
                if index == 1 {
                    self.alternate = value as u8;
                    self.source.clear();
                }
                0
            }
            (129, 10) if self.configuration == 1 && index <= 1 && size == 1 => {
                dst[0] = if index == 0 { 0 } else { self.alternate };
                1
            }
            (128..=130, 0) if size == 2 => {
                dst[..2].fill(0);
                2
            }
            (162, 129) if value == 256 && index == 129 && size == 3 => {
                dst[..3].copy_from_slice(&[128, 187, 0]);
                3
            }
            _ => -32,
        }
    }

    /// Les deux canaux du moteur sont identiques : on garde le gauche, en PCM16.
    fn capture(&mut self, mono: &mut [u8]) {
        self.scratch.resize(mono.len(), 0.0);
        self.source.read(&mut self.scratch);
        for (out, pair) in mono.chunks_exact_mut(2).zip(self.scratch.chunks_exact(2)) {
            let v = pair[0];
            let pcm = if v.is_finite() { (v.clamp(-1.0, 1.0) * 32768.0).round_ties_even() as i32 } else { 0 };
            out.copy_from_slice(&(pcm.clamp(-32768, 32767) as i16).to_le_bytes());
        }
    }
}

struct Transfer {
    id: i32,
    frame: i32,
    count: usize,
    due: Instant,
}

fn get(b: &[u8], i: usize) -> i32 {
    i32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn put(b: &mut [u8], i: usize, v: i32) {
    b[i..i + 4].copy_from_slice(&v.to_be_bytes());
}

fn require(valid: bool) -> io::Result<()> {
    if valid {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "requête USB/IP inattendue"))
    }
}

fn header(id: i32, status: i32, length: usize) -> [u8; 48] {
    let mut h = [0; 48];
    put(&mut h, 0, 3);
    put(&mut h, 4, id);
    put(&mut h, 20, status);
    put(&mut h, 24, length as i32);
    put(&mut h, 32, -1);
    h
}

/// Arrête le serveur depuis un autre fil.
#[derive(Clone, Default)]
pub struct Stop {
    stopped: Arc<AtomicBool>,
    client: Arc<Mutex<Option<TcpStream>>>,
    port: u16,
}

impl Stop {
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        match self.client.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
            Some(client) => drop(client.shutdown(std::net::Shutdown::Both)),
            // Réveille accept() ; le fil voit alors l'arrêt demandé.
            None => drop(TcpStream::connect((Ipv4Addr::LOCALHOST, self.port))),
        }
    }
}

pub struct Server {
    microphone: Microphone,
    listener: TcpListener,
    pub bus: String,
    pub port: u16,
    stop: Stop,
}

impl Server {
    pub fn new(source: Queue, name: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        let port = listener.local_addr()?.port();
        let mut random = [0u8; 12];
        getrandom::getrandom(&mut random).map_err(|e| io::Error::other(e.to_string()))?;
        let bus = format!("1-{}", random.iter().map(|b| format!("{b:02X}")).collect::<String>());
        Ok(Self {
            microphone: Microphone::new(source, name),
            listener,
            bus,
            port,
            stop: Stop { port, ..Stop::default() },
        })
    }

    pub fn stopper(&self) -> Stop {
        self.stop.clone()
    }

    /// Sert un seul client. `allow` le vérifie avant toute donnée USB.
    pub fn run(mut self, allow: impl FnOnce(&TcpStream) -> io::Result<()>) -> io::Result<()> {
        let (mut stream, _) = self.listener.accept()?;
        if self.stop.stopped.load(Ordering::SeqCst) {
            return Ok(());
        }
        *self.stop.client.lock().unwrap_or_else(|p| p.into_inner()) = Some(stream.try_clone()?);
        allow(&stream)?;
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(Duration::from_secs(4)))?;
        let result = self.serve(&mut stream);
        self.microphone.reset();
        match result {
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(()),
            other => other,
        }
    }

    fn import(&self, stream: &mut TcpStream) -> io::Result<()> {
        let mut request = [0; 40];
        stream.set_read_timeout(Some(Duration::from_secs(4)))?;
        stream.read_exact(&mut request)?;
        let mut bus = [0u8; 32];
        bus[..self.bus.len()].copy_from_slice(self.bus.as_bytes());
        // Comparaison à durée constante du nom secret.
        let differs = request[8..].iter().zip(&bus).fold(0, |acc, (a, b)| acc | (a ^ b));
        require(get(&request, 0) == 0x0111_8003u32 as i32 && get(&request, 4) == 0 && differs == 0)?;
        let mut reply = [0u8; 320];
        put(&mut reply, 0, 0x0111_0003);
        let path = format!("/sys/devices/micfilter/{}", self.bus);
        reply[8..8 + path.len()].copy_from_slice(path.as_bytes());
        reply[264..296].copy_from_slice(&bus);
        put(&mut reply, 296, 1);
        put(&mut reply, 300, 1);
        put(&mut reply, 304, 2);
        for i in 0..6 {
            reply[308 + i] = DEVICE[8 + (i ^ 1)];
        }
        reply[317] = 1;
        reply[318] = 1;
        reply[319] = 2;
        stream.write_all(&reply)
    }

    fn serve(&mut self, stream: &mut TcpStream) -> io::Result<()> {
        self.import(stream)?;
        let mut pending: Vec<Transfer> = Vec::with_capacity(16);
        while !self.stop.stopped.load(Ordering::SeqCst) {
            if let Some(first) = pending.first() {
                let wait = first.due.saturating_duration_since(Instant::now());
                if wait.is_zero() {
                    let job = pending.remove(0);
                    self.respond(stream, &job)?;
                    continue;
                }
                if !readable(stream, Some(wait))? {
                    continue;
                }
            } else if !readable(stream, None)? {
                continue;
            }
            self.receive(stream, &mut pending)?;
        }
        Ok(())
    }

    fn respond(&mut self, stream: &mut TcpStream, job: &Transfer) -> io::Result<()> {
        let length = job.count * PACKET;
        let mut reply = vec![0; 48 + length + 16 * job.count];
        reply[..48].copy_from_slice(&header(job.id, 0, length));
        put(&mut reply, 28, job.frame);
        put(&mut reply, 32, job.count as i32);
        self.microphone.capture(&mut reply[48..48 + length]);
        for i in 0..job.count {
            let p = 48 + length + 16 * i;
            put(&mut reply, p, (i * PACKET) as i32);
            put(&mut reply, p + 4, PACKET as i32);
            put(&mut reply, p + 8, PACKET as i32);
        }
        stream.write_all(&reply)
    }

    fn receive(&mut self, stream: &mut TcpStream, pending: &mut Vec<Transfer>) -> io::Result<()> {
        let mut request = [0; 48];
        stream.set_read_timeout(Some(Duration::from_secs(4)))?;
        stream.read_exact(&mut request)?;
        let (id, length, count) = (get(&request, 4), get(&request, 24), get(&request, 32));
        require(get(&request, 8) == 0x10001)?;
        if get(&request, 0) == 2 {
            // Annulation d'un transfert en attente.
            let target = get(&request, 20);
            let found = pending.iter().position(|t| t.id == target);
            if let Some(i) = found {
                pending.remove(i);
            }
            let mut reply = [0; 48];
            put(&mut reply, 0, 4);
            put(&mut reply, 4, id);
            put(&mut reply, 20, if found.is_none() { 0 } else { -104 });
            return stream.write_all(&reply);
        }
        require(get(&request, 0) == 1)?;
        if get(&request, 16) == 0 {
            require(
                (count == 0 || count == -1)
                    && (0..=4096).contains(&length)
                    && length == u16::from_le_bytes([request[46], request[47]]) as i32
                    && get(&request, 12) == (request[40] >> 7) as i32,
            )?;
            if get(&request, 12) == 0 && length != 0 {
                stream.read_exact(&mut vec![0; length as usize])?;
                return stream.write_all(&header(id, -32, 0));
            }
            let mut data = [0u8; 256];
            let room = (length as usize).min(256);
            let n = self.microphone.control(&request[40..], &mut data[..room]);
            if !self.microphone.active() {
                for job in pending.drain(..) {
                    stream.write_all(&header(job.id, -104, 0))?;
                }
            }
            let n_out = n.max(0) as usize;
            stream.write_all(&header(id, n.min(0), n_out))?;
            return stream.write_all(&data[..n_out]);
        }
        require(
            get(&request, 16) == 1
                && get(&request, 12) == 1
                && (1..=32).contains(&count)
                && length == PACKET as i32 * count
                && pending.len() < 16,
        )?;
        let count = count as usize;
        let mut info = vec![0; 16 * count];
        stream.read_exact(&mut info)?;
        for i in 0..count {
            require(get(&info, i * 16) == (PACKET * i) as i32 && get(&info, i * 16 + 4) == PACKET as i32)?;
        }
        if !self.microphone.active() {
            return stream.write_all(&header(id, -32, 0));
        }
        let now = Instant::now();
        let start = pending.last().map_or(now, |t| t.due.max(now));
        pending.push(Transfer { id, frame: get(&request, 28), count, due: start + Duration::from_millis(count as u64) });
        Ok(())
    }
}

/// Attend des données, au plus `timeout` (`Socket.Poll` dans l'original).
fn readable(stream: &TcpStream, timeout: Option<Duration>) -> io::Result<bool> {
    use std::os::windows::io::AsRawSocket;
    use windows::Win32::Networking::WinSock::{WSAPoll, POLLRDNORM, SOCKET, WSAPOLLFD};
    let ms = match timeout {
        None => -1,
        Some(t) => t.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32,
    };
    let mut fd = WSAPOLLFD { fd: SOCKET(stream.as_raw_socket() as usize), events: POLLRDNORM, revents: Default::default() };
    // SAFETY: un seul descripteur valide pendant tout l'appel.
    let n = unsafe { WSAPoll(&mut fd, 1, ms) };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(n > 0)
}
