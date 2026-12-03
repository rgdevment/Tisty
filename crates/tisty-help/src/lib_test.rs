use super::*;

#[test]
fn every_page_has_its_twin_in_the_other_language() {
    assert_eq!(EN.len(), ES.len());
    for (one, other) in EN.iter().zip(ES) {
        assert_eq!(one.order, other.order, "{} has no twin", one.page);
    }
}

#[test]
fn every_page_says_something_under_its_own_title() {
    for one in EN.iter().chain(ES) {
        assert!(!one.title().is_empty(), "{} has no title", one.page);
        assert!(
            one.readable("en").trim().len() > 80,
            "{} says almost nothing",
            one.page
        );
    }
}

#[test]
fn a_page_is_named_as_tisty_app_names_it() {
    assert_eq!(slugify("Instalación"), "instalacion");
    assert_eq!(
        slugify("Qué-puede-hacer-un-agente"),
        "que-puede-hacer-un-agente"
    );
    assert_eq!(slugify("Keyboard-Shortcuts"), "keyboard-shortcuts");
    assert_eq!(slugify("Páginas-y-PDF"), "paginas-y-pdf");
    assert_eq!(found("es", "").map(|one| one.page), Some("Inicio"));
    assert_eq!(
        found("en", "sync-and-backup").map(|one| one.page),
        Some("Sync-and-Backup")
    );
}

#[test]
fn every_link_between_pages_lands_on_one() {
    for lang in ["en", "es"] {
        for one in pages(lang) {
            let read = one.readable(lang);
            let prose: String = read.split('`').step_by(2).collect();
            assert!(!prose.contains("[["), "{} keeps a wiki link", one.page);
            for link in read.split(SCHEME).skip(1) {
                let slug = link.split([')', '#']).next().unwrap_or_default();
                assert!(
                    found(lang, slug).is_some(),
                    "{} links to {slug:?}",
                    one.page
                );
            }
        }
    }
}

#[test]
fn a_picture_is_kept_as_one_the_window_can_show_or_stand_in_for() {
    let read = readable(
        "# Title\n\n<img src=\"https://example.invalid/a.png\" alt=\"Tisty\"/>\n",
        "en",
    );
    assert_eq!(read.trim(), "![Tisty](https://example.invalid/a.png)");
    let all = pictures("es");
    assert!(!all.is_empty());
    assert!(all.iter().all(|url| url.starts_with("https://")));
    let weightless: Vec<&String> = all
        .iter()
        .filter(|url| weight(url).is_none_or(|bytes| bytes == 0))
        .collect();
    assert!(weightless.is_empty(), "no weight for {weightless:?}");
}

#[test]
fn a_name_written_as_code_stays_as_written() {
    for lang in ["en", "es"] {
        let read: String = pages(lang)
            .iter()
            .map(|one| readable(one.body, lang))
            .collect();
        assert!(read.contains("`[[Plan|"), "{lang}");
        assert!(
            read.contains("`![[file]]`") || read.contains("`![[archivo]]`"),
            "{lang}"
        );
    }
}
