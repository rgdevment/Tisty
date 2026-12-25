use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::event::{DocAdd, Op};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;
use crate::plugin_bridge::lacks::testing::Shut;

const PICTURE: &str = "attachments/map-1a2b3c4d.png";

fn a_photo(wide: u32, tall: u32) -> Vec<u8> {
    let pixels = RgbImage::from_fn(wide, tall, |x, y| {
        Rgb([(x % 255) as u8, (y % 255) as u8, 90])
    });
    let mut out = Vec::new();
    DynamicImage::ImageRgb8(pixels)
        .write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Jpeg)
        .unwrap();
    out
}

fn laid(data: &Path, reference: &str, bytes: &[u8]) {
    let at = data.join(reference);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, bytes).unwrap();
}

fn decoded(said: &str, kind: &str) -> Vec<u8> {
    let body = said
        .strip_prefix(&format!("data:{kind};base64,"))
        .unwrap_or_else(|| panic!("{said:.40}"));
    STANDARD.decode(body).unwrap()
}

fn reading(permissions: &[&str]) -> Installed {
    let granted: Vec<Grant> = permissions
        .iter()
        .map(|one| Grant {
            id: (*one).to_owned(),
            required: false,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: "brain-viewer".to_owned(),
        name: "Brain".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

// A document that shows the picture, indexed, with the picture kept on this computer.
fn shown_with_a_picture(tmp: &Path) -> Mutex<Session> {
    shown_with(tmp, PICTURE, &a_photo(1_200, 600))
}

fn shown_with(tmp: &Path, reference: &str, holds: &[u8]) -> Mutex<Session> {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Mutex::new(Session::at(paths.clone()).unwrap());
    {
        let mut now = session.lock().unwrap();
        let body = format!("# Map\n\n![map]({reference})\n");
        let made =
            tisty_core::docs::create(&now.paths.docs(), &now.config.device_id, &body).unwrap();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(tisty_core::event::Said::of(&body)),
            file: made.id.clone(),
            order: made.id,
            folder: None,
            page_of: None,
            task_of: None,
            edited: None,
        };
        now.commit(Op::DocAdd {
            id: Ulid::generate(),
            d,
        })
        .unwrap();
        Arc::make_mut(&mut now.state)
            .kept
            .insert(reference.to_owned(), ("print".into(), 4_096));
    }
    laid(paths.data(), reference, holds);
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    session
}

#[test]
fn only_the_files_methods_are_answered_here() {
    assert!(answers(Method::LinksGetFile));
    assert!(answers(Method::LinksGetPreview));
    assert!(!answers(Method::LinksGetCard));
    assert!(!answers(Method::DocsGet));
}

#[test]
fn a_photo_comes_back_made_anew_and_no_wider_than_a_card() {
    let tmp = tempfile::tempdir().unwrap();
    laid(tmp.path(), PICTURE, &a_photo(1_200, 600));

    let said = thumb(PICTURE, tmp.path(), None).unwrap();

    let made = image::load_from_memory(&decoded(&said, "image/jpeg")).unwrap();
    assert_eq!(
        (made.width(), made.height()),
        (THUMB_LONGEST, THUMB_LONGEST / 2)
    );
}

#[test]
fn what_cannot_be_made_anew_has_no_picture_and_its_file_never_goes_out() {
    let tmp = tempfile::tempdir().unwrap();
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"4\"/>";
    for (id, holds) in [
        ("attachments/plan-1a2b3c4d.svg", svg.as_slice()),
        ("attachments/trip-1a2b3c4d.avif", b"\0\0\0\x1cftypavif"),
        ("attachments/fake-1a2b3c4d.webp", b"plain words"),
        ("attachments/fake-1a2b3c4d.gif", b"plain words"),
        ("attachments/notes-1a2b3c4d.txt", b"plain words"),
    ] {
        laid(tmp.path(), id, holds);
        assert_eq!(thumb(id, tmp.path(), None), None, "{id}");
    }
}

#[test]
fn a_real_webp_and_a_gif_that_moves_are_drawn_anew() {
    let tmp = tempfile::tempdir().unwrap();
    let picture = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        1_200,
        600,
        image::Rgb([200, 120, 40]),
    ));
    let mut webp = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut webp, image::ImageFormat::WebP)
        .unwrap();
    let mut gif = Vec::new();
    let mut frames = image::codecs::gif::GifEncoder::new(&mut gif);
    for _ in 0..2 {
        frames
            .encode_frame(image::Frame::new(picture.to_rgba8()))
            .unwrap();
    }
    drop(frames);
    for (id, holds) in [
        ("attachments/trip-1a2b3c4d.webp", webp.into_inner()),
        ("attachments/wave-1a2b3c4d.gif", gif),
    ] {
        laid(tmp.path(), id, &holds);
        let said = thumb(id, tmp.path(), None).unwrap();
        let made = image::load_from_memory(&decoded(&said, "image/jpeg")).unwrap();
        assert_eq!(
            (made.width(), made.height()),
            (THUMB_LONGEST, THUMB_LONGEST / 2),
            "{id}"
        );
    }
}

#[test]
fn a_heic_is_drawn_by_the_system_first_and_has_no_picture_where_it_cannot() {
    let tmp = tempfile::tempdir().unwrap();
    laid(
        tmp.path(),
        "attachments/trip-1a2b3c4d.HEIC",
        &a_photo(1_200, 600),
    );
    laid(tmp.path(), "attachments/torn-1a2b3c4d.heic", b"no photo");

    let said = thumb("attachments/trip-1a2b3c4d.HEIC", tmp.path(), None).unwrap();

    let made = image::load_from_memory(&decoded(&said, "image/jpeg")).unwrap();
    assert_eq!(
        (made.width(), made.height()),
        (THUMB_LONGEST, THUMB_LONGEST / 2)
    );
    assert_eq!(
        thumb("attachments/torn-1a2b3c4d.heic", tmp.path(), None),
        None
    );
}

#[test]
fn a_file_that_is_not_here_has_no_picture() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(thumb(PICTURE, tmp.path(), None), None);
}

#[test]
fn a_file_the_plugin_sees_beside_a_document_tells_its_size_and_its_picture() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    let record = reading(&["links.read", "docs.read"]);
    let asked = json!({ "id": PICTURE });

    let facts = call(&session, &record, Method::LinksGetFile, &asked, &|| false).unwrap();
    let picture = call(&session, &record, Method::LinksGetPreview, &asked, &|| {
        false
    })
    .unwrap();

    assert_eq!(facts["bytes"], 4_096);
    assert!(facts["changedAt"].as_str().is_some(), "{facts}");
    assert!(
        picture["image"]
            .as_str()
            .is_some_and(|one| one.starts_with("data:image/jpeg;base64,")),
        "{picture:.60}"
    );
}

#[test]
fn a_file_seen_that_is_no_picture_has_a_null_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    laid(&tmp.path().join("data"), PICTURE, b"plain words");
    let record = reading(&["links.read", "docs.read"]);

    let preview = call(
        &session,
        &record,
        Method::LinksGetPreview,
        &json!({ "id": PICTURE }),
        &|| false,
    )
    .unwrap();

    assert_eq!(preview, Value::Null);
}

#[test]
fn a_file_beside_nothing_the_plugin_reads_is_denied() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    let asked = json!({ "id": PICTURE });

    for method in [Method::LinksGetFile, Method::LinksGetPreview] {
        let got = call(&session, &reading(&["links.read"]), method, &asked, &|| {
            false
        });
        assert_eq!(got.unwrap_err(), Refused::Missing);
    }
}

#[test]
fn a_plugin_without_links_read_is_denied_a_file_its_network_shows() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    let asked = json!({ "id": PICTURE });

    for method in [Method::LinksGetFile, Method::LinksGetPreview] {
        let got = call(&session, &reading(&["docs.read"]), method, &asked, &|| {
            false
        });
        assert_eq!(got.unwrap_err(), Refused::Denied);
    }
}

#[test]
fn an_unknown_file_is_denied_and_an_id_that_is_not_text_is_invalid() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    let record = reading(&["links.read", "docs.read"]);
    let unknown = json!({ "id": "attachments/gone-1a2b3c4d.png" });

    let got = call(&session, &record, Method::LinksGetFile, &unknown, &|| false);
    assert_eq!(got.unwrap_err(), Refused::Missing);
    for args in [json!({}), json!({ "id": 7 }), json!({ "id": null })] {
        let got = call(&session, &record, Method::LinksGetPreview, &args, &|| false);
        assert_eq!(got.unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn a_call_stopped_while_it_looks_is_cancelled() {
    let tmp = tempfile::tempdir().unwrap();
    let session = shown_with_a_picture(tmp.path());
    let record = reading(&["links.read", "docs.read"]);

    let got = call(
        &session,
        &record,
        Method::LinksGetFile,
        &json!({ "id": PICTURE }),
        &|| true,
    );

    assert_eq!(got.unwrap_err(), Refused::Cancelled);
}

#[test]
fn a_picture_only_in_a_shared_folder_the_system_shut_is_told_as_kept_out() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let shared = tmp.path().join("shared");
    laid(&shared, PICTURE, b"away");
    let _shut = Shut::at(&shared);

    let lacks = kept_out(PICTURE, &paths, Some(&shared)).unwrap();
    assert_eq!(lacks.why(), Refused::Barred);
    assert_eq!(
        shared_shut(&paths.private(), Some(&shared)),
        Some(lacks),
        "the status says what the call did"
    );

    laid(paths.data(), PICTURE, b"here");
    assert_eq!(kept_out(PICTURE, &paths, Some(&shared)), None);
}

#[test]
fn a_picture_that_is_nowhere_is_not_told_as_kept_out() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));

    assert_eq!(kept_out(PICTURE, &paths, None), None);
    assert_eq!(kept_out(PICTURE, &paths, Some(tmp.path())), None);
    assert_eq!(
        kept_out(PICTURE, &paths, Some(&tmp.path().join("gone"))),
        None
    );
}

#[test]
fn an_svg_and_an_avif_go_to_the_window_as_they_are_up_to_their_size() {
    let tmp = tempfile::tempdir().unwrap();
    for (id, kind, most) in [
        (
            "attachments/plan-1a2b3c4d.SVG",
            "image/svg+xml",
            SVG_AT_MOST,
        ),
        ("attachments/trip-1a2b3c4d.avif", "image/avif", AVIF_AT_MOST),
    ] {
        let mut holds = vec![b'a'; most as usize];
        laid(tmp.path(), id, &holds);
        let said = for_the_window(id, tmp.path(), None).unwrap();
        assert!(decoded(&said, kind) == holds, "{id}");
        holds.push(b'a');
        laid(tmp.path(), id, &holds);
        assert!(for_the_window(id, tmp.path(), None).is_none(), "{id}");
    }
}

#[test]
fn no_other_file_goes_to_the_window() {
    let tmp = tempfile::tempdir().unwrap();
    for id in [
        PICTURE,
        "attachments/wave-1a2b3c4d.gif",
        "attachments/trip-1a2b3c4d.webp",
        "attachments/trip-1a2b3c4d.heic",
        "attachments/page-1a2b3c4d.html",
        "attachments/notes-1a2b3c4d.txt",
        "attachments/plan-1a2b3c4d.svgz",
        "attachments/plain",
    ] {
        laid(tmp.path(), id, b"plain words");
        assert_eq!(for_the_window(id, tmp.path(), None), None, "{id}");
    }
    let gone = "attachments/gone-1a2b3c4d.svg";
    assert_eq!(for_the_window(gone, tmp.path(), None), None);
}

#[test]
fn the_preview_of_an_svg_the_plugin_sees_is_for_the_window_to_draw() {
    let tmp = tempfile::tempdir().unwrap();
    let id = "attachments/plan-1a2b3c4d.svg";
    let session = shown_with(tmp.path(), id, b"<svg/>");
    let record = reading(&["links.read", "docs.read"]);

    let preview = call(
        &session,
        &record,
        Method::LinksGetPreview,
        &json!({ "id": id }),
        &|| false,
    )
    .unwrap();

    assert_eq!(
        decoded(preview["image"].as_str().unwrap(), "image/svg+xml"),
        b"<svg/>"
    );
}
