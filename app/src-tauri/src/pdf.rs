use std::path::PathBuf;
use std::sync::mpsc::Sender;

use crate::platform::{Current, Pdf};

// The margins the page already prints with, 22 mm above and below and 20 mm at the sides.
pub(crate) const TOP: f64 = 22.0 / 25.4;
pub(crate) const SIDE: f64 = 20.0 / 25.4;

/// The sheet in inches, as both engines take it.
pub fn leaf(paper: &str) -> (f64, f64) {
    let (named, turned) = paper
        .strip_suffix("-landscape")
        .map_or((paper, false), |one| (one, true));
    let (wide, tall) = match named {
        "letter" => (8.5, 11.0),
        "folio" => (8.5, 13.0),
        "tabloid" => (11.0, 17.0),
        _ => (210.0 / 25.4, 297.0 / 25.4),
    };
    if turned { (tall, wide) } else { (wide, tall) }
}

/// The window's own engine lays the page out on paper, so the PDF is the page as it is drawn.
pub fn print(
    window: &tauri::WebviewWindow,
    to: PathBuf,
    sheet: (f64, f64),
    done: Sender<bool>,
) -> tauri::Result<()> {
    window.with_webview(move |platform| Current.started(&platform, &to, sheet, done))
}
