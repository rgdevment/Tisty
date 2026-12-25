use tauri::image::Image;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tisty_plugin::bridge::holds;

use crate::plugin_bridge::Approved;
use crate::{Answer, Refusal};

pub const PERMISSION: &str = "ui.copy";
const LONGEST_TEXT: usize = 900_000;
const LARGEST_IMAGE: usize = 32 << 20;
const LONGEST_SIDE: u32 = 16_384;
const MOST_PIXELS: u64 = 17_000_000;
const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const HEADER: &[u8] = b"\0\0\0\rIHDR";

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Content {
    Text(String),
    Png(Vec<u8>),
}

fn plain(said: &str) -> Answer<String> {
    if said.encode_utf16().count() > LONGEST_TEXT {
        return Err(Refusal::of("too-big"));
    }
    let kept: String = said
        .chars()
        .filter(|one| !one.is_control() || matches!(one, '\n' | '\r' | '\t'))
        .collect();
    match kept.is_empty() {
        true => Err(Refusal::of("invalid")),
        false => Ok(kept),
    }
}

fn sides(bytes: &[u8]) -> Option<(u32, u32)> {
    let rest = bytes.strip_prefix(SIGNATURE)?.strip_prefix(HEADER)?;
    let (wide, rest) = rest.split_first_chunk::<4>()?;
    let (tall, _) = rest.split_first_chunk::<4>()?;
    Some((u32::from_be_bytes(*wide), u32::from_be_bytes(*tall)))
}

fn pictured(bytes: &[u8]) -> Answer<Image<'static>> {
    if bytes.len() > LARGEST_IMAGE {
        return Err(Refusal::of("too-big"));
    }
    let (wide, tall) = sides(bytes).ok_or_else(|| Refusal::of("invalid"))?;
    if wide == 0 || tall == 0 {
        return Err(Refusal::of("invalid"));
    }
    if wide.max(tall) > LONGEST_SIDE || u64::from(wide) * u64::from(tall) > MOST_PIXELS {
        return Err(Refusal::of("too-big"));
    }
    Image::from_bytes(bytes).map_err(|_| Refusal::of("invalid"))
}

fn may_copy(approved: &Approved, id: &str) -> Answer<()> {
    approved
        .record(id)
        .filter(|record| holds(record, PERMISSION))
        .map(|_| ())
        .ok_or_else(|| Refusal::of("stopped"))
}

#[tauri::command(async)]
pub fn plugin_copy(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    id: String,
    content: Content,
) -> Answer<()> {
    may_copy(&approved, &id)?;
    let clipboard = app.clipboard();
    let copied = match content {
        Content::Text(said) => clipboard.write_text(plain(&said)?),
        Content::Png(bytes) => clipboard.write_image(&pictured(&bytes)?),
    };
    copied.map_err(|_| Refusal::of("failed"))
}

#[cfg(test)]
#[path = "plugin_copy_test.rs"]
mod tests;
