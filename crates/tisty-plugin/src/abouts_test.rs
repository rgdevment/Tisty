use super::*;

const SAID: &str = r#"{
    "day-weather": {"about": "Base.", "locales": {"es": "En español.\nOtra línea.", "en": "In English."}},
    "one-tongue": {"about": "Only this."},
    "hides": {"about": "Fine.", "locales": {"es": "gnp\u202e.exe"}},
    "later": {"about": "Known.", "pictures": ["x"]}
}"#;

fn named(bytes: &[u8]) -> Named {
    Named {
        url: "https://example.com/abouts.json".to_owned(),
        sha256: sha256(bytes),
        size: bytes.len() as u64,
    }
}

fn read() -> Abouts {
    Abouts::read(SAID.as_bytes(), &named(SAID.as_bytes())).unwrap()
}

#[test]
fn it_is_told_in_the_language_asked_for_then_in_english_then_as_written() {
    let all = read();

    assert_eq!(
        all.of("day-weather", "es"),
        Some("En español.\nOtra línea.")
    );
    assert_eq!(all.of("day-weather", "fr"), Some("In English."));
    assert_eq!(all.of("one-tongue", "es"), Some("Only this."));
    assert_eq!(all.of("later", "es"), Some("Known."));
    assert_eq!(all.of("nobody", "es"), None);
}

#[test]
fn a_text_that_hides_or_reorders_is_passed_over() {
    assert_eq!(read().of("hides", "es"), Some("Fine."));
}

#[test]
fn only_the_very_bytes_the_index_named_are_read() {
    let changed = SAID.replace("Base.", "Else.");

    assert!(Abouts::read(changed.as_bytes(), &named(SAID.as_bytes())).is_none());
    assert!(Abouts::read(&SAID.as_bytes()[1..], &named(SAID.as_bytes())).is_none());
    assert!(Abouts::read(b"[]", &named(b"[]")).is_none());
}

#[test]
fn a_name_for_them_has_to_be_served_safely_and_within_its_limit() {
    let fine = named(b"{}");
    assert!(fine.well_formed());
    for bad in [
        Named {
            url: "http://example.com/abouts.json".to_owned(),
            ..fine.clone()
        },
        Named {
            sha256: "a".repeat(63),
            ..fine.clone()
        },
        Named {
            size: 0,
            ..fine.clone()
        },
        Named {
            size: MOST_BYTES as u64 + 1,
            ..fine
        },
    ] {
        assert!(!bad.well_formed(), "{bad:?}");
    }
}
