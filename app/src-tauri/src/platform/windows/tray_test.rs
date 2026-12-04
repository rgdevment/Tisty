use super::{ON_DARK, ON_LIGHT, for_bar};

fn ink(png: &[u8]) -> u32 {
    let art = tauri::image::Image::from_bytes(png).expect("tray icon is a png");
    let pixels = art.rgba();
    let (sum, seen) = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .fold((0u64, 0u64), |(sum, seen), px| {
            if px[3] < 128 {
                return (sum, seen);
            }
            let grey = (px[0] as u64 * 299 + px[1] as u64 * 587 + px[2] as u64 * 114) / 1000;
            (sum + grey, seen + 1)
        });
    assert!(seen > 0, "the icon is fully transparent");
    (sum / seen) as u32
}

#[test]
fn each_tray_icon_is_inked_against_the_bar_it_sits_on() {
    assert!(ink(ON_DARK) > 160, "on-dark must be pale: {}", ink(ON_DARK));
    assert!(
        ink(ON_LIGHT) < 96,
        "on-light must be dark: {}",
        ink(ON_LIGHT)
    );
}

#[test]
fn a_light_taskbar_gets_the_dark_icon() {
    assert!(ink(for_bar(false)) < 96, "a light bar needs dark ink");
    assert!(ink(for_bar(true)) > 160, "a dark bar needs pale ink");
}
