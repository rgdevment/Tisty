use std::io::Read;
use tisty_core::arriving::{from_html, from_word, tidied};
use tisty_core::leaving_word::to_word;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x01\x90\0\0\0\xc8\x08\x02\0\0\0";

fn back(bytes: &[u8]) -> (String, usize) {
    let word = from_word(bytes).expect("a Word file Word can open");
    (tidied(&from_html(&word.html)).body, word.pictures.len())
}

#[test]
fn a_document_goes_out_as_word_and_comes_back_as_it_was() {
    let body = "# Plan\n\n**Dato** y ==marcado== y [web](https://x.y)\n\n- uno\n- dos\n\n1. primero\n\n```\nlet x = 1;\n  y\n```\n\n| a | b |\n| --- | --- |\n| 1 | 2 |";
    let bytes = to_word(&[body.to_string()], None, &mut |_| None).unwrap();
    let (said, _) = back(&bytes);

    for piece in [
        "# Plan",
        "**Dato**",
        "==marcado==",
        "[web](https://x.y)",
        "- uno",
        "1. primero",
        "```\nlet x = 1;\n  y\n```",
        "| a | b |",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
}

#[test]
fn a_picture_travels_inside_and_one_word_cannot_show_stays_its_words() {
    let body = "![logo](logo-0006bf09.png)\n\n![otra](otra-0006bf10.webp)";
    let mut asked = Vec::new();
    let bytes = to_word(&[body.to_string()], None, &mut |src| {
        asked.push(src.to_string());
        Some(if src.ends_with(".png") {
            PNG.to_vec()
        } else {
            b"RIFF....WEBP".to_vec()
        })
    })
    .unwrap();
    let (said, pictures) = back(&bytes);

    assert_eq!(asked, ["logo-0006bf09.png", "otra-0006bf10.webp"]);
    assert_eq!(pictures, 1);
    assert!(said.contains("otra"), "{said}");
}

#[test]
fn pages_follow_one_another_and_a_link_to_another_document_is_its_words() {
    let pages = [
        "# Uno\n\n[ver](tisty:doc/abc.md)".to_string(),
        "# Dos".to_string(),
    ];
    let (said, _) = back(&to_word(&pages, None, &mut |_| None).unwrap());

    assert!(said.contains("# Uno"), "{said}");
    assert!(said.contains("# Dos"), "{said}");
    assert!(
        said.contains("ver") && !said.contains("tisty:doc"),
        "{said}"
    );
}

#[test]
fn a_cited_task_goes_out_as_its_words_and_nothing_of_the_task() {
    let body = "# Auto\n\n![Cambiar los neumáticos](tisty:task/01J00000000000000000000000)";
    let (said, pictures) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    assert!(said.contains("Cambiar los neumáticos"), "{said}");
    assert!(
        !said.contains("tisty:task") && !said.contains("01J0"),
        "{said}"
    );
    assert_eq!(pictures, 0);
}

const GIF: &[u8] = b"GIF89a\x20\x00\x10\x00\x00\x00\x00";
const JPEG: &[u8] =
    b"\xff\xd8\xff\xe0\x00\x04\x00\x00\xff\xc0\x00\x11\x08\x00\x30\x00\x40\x03\x01\x22\x00";

#[test]
fn a_gif_and_a_jpeg_travel_with_their_own_size() {
    let body = "![g](g-0006bf09.gif) ![j](j-0006bf10.jpg)";
    let bytes = to_word(&[body.to_string()], None, &mut |src| {
        Some(if src.ends_with(".gif") {
            GIF.to_vec()
        } else {
            JPEG.to_vec()
        })
    })
    .unwrap();
    let (_, pictures) = back(&bytes);
    assert_eq!(pictures, 2);
}

#[test]
fn quotes_callouts_tasks_and_a_numbered_list_from_three_come_through() {
    let body = "> dicho\n\n> [!WARNING]\n> cuidado\n\n- [x] hecho\n- [ ] falta\n\n3. tres\n4. cuatro\n   - dentro\n\n| a | b |\n| :-: | --: |\n| 1 | 2 |\n\n==rojo=={red} ==verde=={green} ==azul=={blue} ==rosa=={pink} ==café=={brown} ==gris=={gray} ~~fuera~~ *suave* ++sub++ `x`";
    let (said, _) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    for piece in [
        "dicho",
        "cuidado",
        "☑ hecho",
        "☐ falta",
        "tres",
        "dentro",
        "| a | b |",
        "*suave*",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
}

#[test]
fn a_control_character_xml_forbids_is_left_out_so_word_still_opens_the_file() {
    let body = "# Plan\n\nuno\u{0B}dos\u{0C}tres\u{01} [ve\u{02}r](https://x.y)";
    let (said, _) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    assert!(said.contains("unodostres"), "{said}");
    assert!(said.contains("[ver](https://x.y)"), "{said}");
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut said = String::new();
    zip.by_name(name)
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    said
}

fn word_with(bodies: &[&str], dateline: Option<&str>) -> String {
    let bodies: Vec<String> = bodies.iter().map(|one| one.to_string()).collect();
    part(
        &to_word(&bodies, dateline, &mut |_| None).unwrap(),
        "word/document.xml",
    )
}

const DAY: &str = "6 de diciembre de 2026";

fn dated_paragraph(text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Dateline"/></w:pPr><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#
    )
}

#[test]
fn the_day_goes_right_after_the_title() {
    let xml = word_with(
        &["# Plan

Text"],
        Some(DAY),
    );
    let title = xml.find("Plan").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    let text = xml.find("Text").unwrap();
    assert!(title < day && day < text, "{xml}");
    assert_eq!(xml.matches("w:val=\"Dateline\"").count(), 1);
}

#[test]
fn front_matter_draws_nothing_so_the_title_after_it_is_the_first_block() {
    let xml = word_with(
        &["---
date: 2026-01-02
---

# Plan

Text"],
        Some(DAY),
    );
    let title = xml.find("Plan").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    assert!(title < day && day < xml.find("Text").unwrap(), "{xml}");
}

#[test]
fn a_paragraph_title_gets_the_day_too() {
    let xml = word_with(
        &["Solo un párrafo

Otro"],
        Some(DAY),
    );
    let first = xml.find("Solo un párrafo").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    assert!(first < day && day < xml.find("Otro").unwrap(), "{xml}");
}

#[test]
fn no_day_when_the_first_block_is_a_list_or_a_small_heading() {
    for body in [
        "- uno
- dos

Text",
        "#### Menor

Text",
    ] {
        let xml = word_with(&[body], Some(DAY));
        assert!(!xml.contains("Dateline"), "{body:?}: {xml}");
    }
}

#[test]
fn the_day_is_said_once_and_not_on_the_second_page() {
    let xml = word_with(
        &[
            "# Uno

A", "# Dos

B",
        ],
        Some(DAY),
    );
    assert_eq!(xml.matches("w:val=\"Dateline\"").count(), 1, "{xml}");
    assert!(xml.find("Dateline").unwrap() < xml.find("Dos").unwrap());
}

#[test]
fn nothing_is_added_when_there_is_no_day() {
    let xml = word_with(
        &["# Plan

Text"],
        None,
    );
    assert!(!xml.contains("Dateline"), "{xml}");
}

#[test]
fn the_day_is_escaped_for_xml() {
    let xml = word_with(&["# Plan"], Some("<a & b>"));
    assert!(xml.contains("&lt;a &amp; b&gt;"), "{xml}");
    assert!(!xml.contains("<a & b>"), "{xml}");
}

#[test]
fn the_dateline_style_exists_and_a_dated_file_still_comes_back_as_it_was() {
    let bytes = to_word(
        &["# Plan

Text"
            .to_string()],
        Some(DAY),
        &mut |_| None,
    )
    .unwrap();
    assert!(part(&bytes, "word/styles.xml").contains(r#"w:styleId="Dateline""#));
    let (said, _) = back(&bytes);
    assert!(said.contains("# Plan") && said.contains("Text"), "{said}");
}

#[test]
fn no_day_when_the_page_opens_with_an_aligned_block_the_print_leaves_out() {
    let xml = word_with(
        &["<div align=\"center\">

Plan

</div>

Intro text"],
        Some(DAY),
    );
    assert!(!xml.contains("Dateline"), "{xml}");
}
