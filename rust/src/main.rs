#![windows_subsystem = "windows"]

use micfilter::{dsp, ui};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // Aperçus des thèmes dans le dossier courant (utilisés par l'installateur).
        Some("--preview") => {
            if ui::preview::skins(std::path::Path::new(".")).is_err() {
                std::process::exit(1);
            }
        }
        Some("test") => std::process::exit(match self_test() {
            Ok(()) => 0,
            Err(e) => {
                let _ = std::fs::write("test.log", format!("ÉCHEC : {e}\n"));
                1
            }
        }),
        Some("--quit") if args.len() == 1 => ui::signal_quit(),
        _ => ui::run(&args),
    }
}

/// Sans périphérique ni réglage : le filtre à chaque niveau, puis le dessin de la fenêtre.
fn self_test() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let module = dsp::Module::load(&exe.with_file_name("rnnoise_mono.dll"))?;
    let format = dsp::Format { rate: 48000, channels: 1, bits: 32 };
    let mut seed = 1u32;
    let noise: Vec<u8> = (0..48000)
        .flat_map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (((seed >> 16) as f32 / 65536.0 - 0.5) * 0.2).to_le_bytes()
        })
        .collect();
    let mut log = String::new();
    for level in [0, 20, 40, 60, 80, 100] {
        let mut pipe = dsp::Pipe::new(&module, level, dsp::Options::from_env())?;
        let mut out = Vec::new();
        pipe.feed(&noise, format, level, &mut out);
        if out.is_empty() || !out.iter().all(|v| v.is_finite()) {
            return Err(format!("filtre au niveau {level}"));
        }
        log += &format!("{level} : crête {:.4}\n", dsp::peak(&out));
    }
    let _gdi = ui::gdi::Gdiplus::start();
    let mut panel = ui::preview::sample(ui::system::Language::from_code("fr"), 0);
    let (w, h) = panel.size();
    ui::preview::save("panel.bmp".as_ref(), w, h, |g| panel.paint(g)).map_err(|e| e.to_string())?;
    std::fs::write("test.log", log).map_err(|e| e.to_string())
}
