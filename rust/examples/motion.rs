//! Images successives des thèmes animés et temps de dessin.

use micfilter::ui::gdi::Gdiplus;
use micfilter::ui::preview::{sample, save};
use micfilter::ui::system::Language;

fn main() -> std::io::Result<()> {
    let _gdi = Gdiplus::start();
    for skin in [4usize, 5] {
        let mut panel = sample(Language::from_code("fr"), skin);
        let (w, h) = panel.size();
        panel.slider.moving_art = true;
        let mut total = 0.0;
        for n in 0..68 {
            panel.slider.seconds = n as f64 * 0.1 + 100.0;
            let start = std::time::Instant::now();
            save(format!("m{skin}-{n:02}.bmp").as_ref(), w, h, |g| panel.paint(g))?;
            total += start.elapsed().as_secs_f64();
        }
        println!("theme {skin} : {:.1} ms par image", total / 68.0 * 1000.0);
    }
    Ok(())
}
