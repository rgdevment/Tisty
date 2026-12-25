use std::collections::BTreeMap;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::{Grant, Installed};
use tisty_plugin::trust::Provenance;

use super::*;

fn record(id: &str, granted: &[&str]) -> Installed {
    let granted: Vec<Grant> = granted
        .iter()
        .map(|one| Grant {
            id: (*one).to_owned(),
            required: false,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: id.to_owned(),
        name: "Probe".into(),
        version: "1.0.0".into(),
        api: "1.0.0".into(),
        print: "abc".into(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn code<T>(answer: Answer<T>) -> Option<&'static str> {
    answer.err().map(|refused| refused.code)
}

fn a_png(wide: u32, tall: u32) -> Vec<u8> {
    let pixels = RgbaImage::from_pixel(wide, tall, Rgba([10, 20, 30, 255]));
    let mut out = Vec::new();
    DynamicImage::ImageRgba8(pixels)
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .unwrap();
    out
}

fn a_header(wide: u32, tall: u32) -> Vec<u8> {
    let mut out = [SIGNATURE, HEADER].concat();
    out.extend_from_slice(&wide.to_be_bytes());
    out.extend_from_slice(&tall.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    out
}

#[test]
fn words_are_kept_as_said_with_their_lines_and_tabs() {
    let said = "create table a (\r\n\tid int\n); á € 😀 <b>&amp;</b>";

    assert_eq!(plain(said).ok().as_deref(), Some(said));
}

#[test]
fn control_characters_are_dropped_from_words_and_no_other_character() {
    let said = "a\u{0}b\u{7}\u{8}\u{b}\u{c}c\u{1b}d\u{7f}\u{85}\u{9f}\ne\rf\tg";
    assert_eq!(plain(said).ok().as_deref(), Some("abcd\ne\rf\tg"));

    let kept = "a\u{200b}b\u{202e}c\u{feff}";
    assert_eq!(plain(kept).ok().as_deref(), Some(kept));
}

#[test]
fn words_with_nothing_left_are_invalid() {
    assert_eq!(code(plain("")), Some("invalid"));
    assert_eq!(code(plain("\u{0}\u{1b}\u{7f}")), Some("invalid"));
}

#[test]
fn words_over_the_limit_are_too_big_counted_in_utf16_units_before_any_is_dropped() {
    assert!(plain(&"a".repeat(LONGEST_TEXT)).is_ok());
    assert_eq!(code(plain(&"a".repeat(LONGEST_TEXT + 1))), Some("too-big"));
    assert!(plain(&"ñ".repeat(LONGEST_TEXT)).is_ok());
    assert!(plain(&"😀".repeat(LONGEST_TEXT / 2)).is_ok());
    assert_eq!(
        code(plain(&"😀".repeat(LONGEST_TEXT / 2 + 1))),
        Some("too-big")
    );
    assert_eq!(
        code(plain(&"\u{0}".repeat(LONGEST_TEXT + 1))),
        Some("too-big")
    );
}

#[test]
fn the_sides_of_a_png_are_read_from_its_header() {
    assert_eq!(sides(&a_png(3, 2)), Some((3, 2)));
    assert_eq!(sides(&a_header(70_000, 1)), Some((70_000, 1)));
    assert_eq!(sides(&a_header(3, 2)[..23]), None);
    assert_eq!(sides(SIGNATURE), None);
    assert_eq!(sides(b""), None);
}

#[test]
fn a_png_is_read_with_its_size() {
    let image = pictured(&a_png(3, 2)).ok().unwrap();

    assert_eq!((image.width(), image.height()), (3, 2));
}

#[test]
fn what_is_not_a_png_is_invalid() {
    let png = a_png(3, 2);
    let mut unsigned = png.clone();
    unsigned[0] = 0;
    for bad in [
        &b""[..],
        b"\xff\xd8\xff\xe0\0\x10JFIF\0",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\"/>",
        b"<!DOCTYPE html><html></html>",
        SIGNATURE,
        &png[..20],
        &unsigned,
    ] {
        assert_eq!(code(pictured(bad)), Some("invalid"), "{bad:?}");
    }
}

#[test]
fn a_sound_header_over_a_broken_body_is_invalid() {
    let png = a_png(3, 2);

    assert_eq!(code(pictured(&png[..33])), Some("invalid"));
    assert_eq!(code(pictured(&a_header(3, 2))), Some("invalid"));
}

#[test]
fn a_png_with_a_side_of_nothing_is_invalid() {
    for (wide, tall) in [(0, 1), (1, 0), (0, 0), (0, 20_000)] {
        assert_eq!(
            code(pictured(&a_header(wide, tall))),
            Some("invalid"),
            "{wide}x{tall}"
        );
    }
}

#[test]
fn a_side_over_the_longest_is_too_big_and_one_at_it_is_read() {
    assert!(pictured(&a_png(LONGEST_SIDE, 1)).is_ok());
    assert!(pictured(&a_png(1, LONGEST_SIDE)).is_ok());

    for (wide, tall) in [
        (LONGEST_SIDE + 1, 1),
        (1, LONGEST_SIDE + 1),
        (u32::MAX, u32::MAX),
    ] {
        assert_eq!(
            code(pictured(&a_header(wide, tall))),
            Some("too-big"),
            "{wide}x{tall}"
        );
    }
}

#[test]
fn more_pixels_than_the_most_is_too_big_before_the_body_is_read() {
    assert_eq!(code(pictured(&a_header(4_000, 4_250))), Some("invalid"));
    assert_eq!(code(pictured(&a_header(4_000, 4_251))), Some("too-big"));
    assert_eq!(
        code(pictured(&a_header(LONGEST_SIDE, LONGEST_SIDE))),
        Some("too-big")
    );
}

#[test]
fn more_bytes_than_the_largest_image_is_too_big_whatever_they_are() {
    let mut bytes = vec![0; LARGEST_IMAGE];
    assert_eq!(code(pictured(&bytes)), Some("invalid"));

    bytes.push(0);
    assert_eq!(code(pictured(&bytes)), Some("too-big"));
}

#[test]
fn what_is_copied_is_words_or_a_png_and_never_both() {
    let read = serde_json::from_value::<Content>;

    assert!(matches!(
        read(serde_json::json!({ "text": "a" })),
        Ok(Content::Text(said)) if said == "a"
    ));
    assert!(matches!(
        read(serde_json::json!({ "png": [137, 80] })),
        Ok(Content::Png(bytes)) if bytes == [137, 80]
    ));
    for bad in [
        serde_json::json!({ "text": "a", "png": [1] }),
        serde_json::json!({ "html": "a" }),
        serde_json::json!({ "Text": "a" }),
        serde_json::json!({}),
        serde_json::json!({ "text": 1 }),
        serde_json::json!({ "png": "a" }),
        serde_json::json!({ "png": [256] }),
        serde_json::json!("text"),
        serde_json::json!(null),
    ] {
        assert!(read(bad.clone()).is_err(), "{bad}");
    }
}

#[test]
fn a_plugin_copies_only_with_its_grant_and_while_open() {
    let approved = Approved::default();
    assert!(approved.open(record("granted", &[PERMISSION])));
    assert!(approved.open(record("bare", &["ui.open", "ui.save"])));

    assert!(may_copy(&approved, "granted").is_ok());
    assert_eq!(code(may_copy(&approved, "bare")), Some("stopped"));
    assert_eq!(code(may_copy(&approved, "unknown")), Some("stopped"));

    approved.close("granted");
    assert_eq!(code(may_copy(&approved, "granted")), Some("stopped"));
}

#[test]
fn a_grant_to_copy_taken_back_while_open_is_not_honoured() {
    let approved = Approved::default();
    approved.open(record("p", &[PERMISSION]));
    assert!(may_copy(&approved, "p").is_ok());

    approved.renew(record("p", &[]));

    assert_eq!(code(may_copy(&approved, "p")), Some("stopped"));
}

#[test]
fn the_permission_to_copy_is_the_one_the_table_knows() {
    assert_eq!(PERMISSION, "ui.copy");
    assert!(tisty_plugin::permission::rule_of(PERMISSION).is_some());
}
