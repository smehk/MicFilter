//! Images de contrôle des écrans que `--preview` ne couvre pas.

use micfilter::ui::gdi::Gdiplus;
use micfilter::ui::popup::{self, Kind, Row};
use micfilter::ui::preview::{sample, save};
use micfilter::ui::system::Language;

fn main() -> std::io::Result<()> {
    let _gdi = Gdiplus::start();
    let fr = Language::from_code("fr");
    let mut panel = sample(fr, 0);
    panel.preferences = true;
    panel.startup = true;
    panel.switch_amount = 1.0;
    panel.auto_update = true;
    panel.voice.ready = true;
    panel.voice.clip = true;
    panel.voice.percent = 80;
    let (w, h) = panel.size();
    save("settings.bmp".as_ref(), w, h, |g| panel.paint(g))?;
    let mut update = sample(fr, 1);
    update.update_percent = 63;
    update.update_shown = 63.0;
    let (w, h) = update.size();
    save("update.bmp".as_ref(), w, h, |g| update.paint(g))?;
    let mut toggle = Row::new(Kind::Toggle, fr.text(4));
    toggle.checked = true;
    let rows = vec![
        Row::new(Kind::Open, fr.text(17)),
        Row::new(Kind::Headset, fr.text(2)),
        toggle,
        Row::new(Kind::Separator, ""),
        Row::new(Kind::Quit, fr.text(18)),
    ];
    let icon = micfilter::ui::gdi::Bitmap::new(48, 60);
    micfilter::ui::art::logo(&icon.graphics(), micfilter::ui::gdi::Rect::new(6, 0, 36, 48), 0.0, 0.0);
    let (w, h) = popup::size(&rows, 1.0);
    save("menu.bmp".as_ref(), w, h, |g| popup::paint(g, &rows, 1.0, Some(0), &icon))
}
