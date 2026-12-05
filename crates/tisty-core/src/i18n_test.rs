use super::*;

#[test]
fn an_unknown_language_reads_in_english() {
    assert_eq!(t("xx", "core.diary.title"), t("en", "core.diary.title"));
    assert_eq!(t("", "core.diary.title"), "Diary");
    assert_eq!(
        found("zz-ZZ", "core.diary.months.may"),
        found("en", "core.diary.months.may")
    );
}

#[test]
fn a_key_a_language_lacks_reads_in_english() {
    assert_eq!(t("xx", "core.diary.title"), "Diary");
    assert_eq!(found("xx", "core.lists.work"), Some("Work"));
    assert_eq!(
        filled(t("xx", "core.leftBehind.alone"), &[]),
        "only on that computer"
    );
    assert_eq!(
        t_with("xx", "core.leftBehind.inFolder", &[("folder", "Docs")]),
        "in another folder (Docs)"
    );
}

#[test]
fn a_key_nobody_has_reads_as_itself_and_is_not_found() {
    assert_eq!(t("en", "no.such.key"), "no.such.key");
    assert_eq!(t("es", "no.such.key"), "no.such.key");
    assert_eq!(found("en", "no.such.key"), None);
    assert_eq!(found("xx", "no.such.key"), None);
    assert_eq!(t_count("en", "no.such.key", 3, &[]), "no.such.key");
}

#[test]
fn a_known_language_reads_in_itself() {
    assert_eq!(t("es", "core.lists.work"), "Trabajo");
    assert_eq!(t("es-CL", "core.diary.months.january"), "Enero");
    assert_eq!(t("en", "core.diary.months.january"), "January");
}

#[test]
fn a_code_in_spanish_in_any_form_is_spanish() {
    for code in ["es", "ES", "es_CL.UTF-8", "es-419", "es_ES@euro"] {
        assert_eq!(lang_of(code), "es", "{code}");
        assert!(code.to_lowercase().starts_with("es"), "{code}");
    }
}

#[test]
fn a_code_in_any_other_language_is_english() {
    for code in [
        "en-US",
        "",
        "xx",
        "  ",
        "pt-BR",
        "en_GB.UTF-8",
        "C",
        "POSIX",
    ] {
        assert_eq!(lang_of(code), "en", "{code:?}");
    }
    for code in ["en-US", "", "xx", "  ", "pt-BR"] {
        assert!(!code.to_lowercase().starts_with("es"), "{code:?}");
    }
}

#[test]
fn a_name_is_filled_wherever_it_stands() {
    assert_eq!(filled("Hi {{name}}.", &[("name", "Ana")]), "Hi Ana.");
    assert_eq!(
        filled("{{a}} and {{b}} and {{a}}", &[("a", "1"), ("b", "2")]),
        "1 and 2 and 1"
    );
    assert_eq!(filled("{{ name }}", &[("name", "Ana")]), "Ana");
    assert_eq!(filled("{{- name}}", &[("name", "Ana")]), "Ana");
    assert_eq!(filled("{{name, uppercase}}", &[("name", "Ana")]), "Ana");
    assert_eq!(filled("{{ - name , lower }}", &[("name", "Ana")]), "Ana");
}

#[test]
fn a_name_nobody_gave_stays_as_written() {
    assert_eq!(filled("{{who}} here", &[("name", "Ana")]), "{{who}} here");
    assert_eq!(filled("{{ who, x }}", &[]), "{{ who, x }}");
}

#[test]
fn an_unclosed_brace_stays_as_written() {
    assert_eq!(filled("a {{name", &[("name", "Ana")]), "a {{name");
    assert_eq!(
        filled("{{name}} then {{open", &[("name", "Ana")]),
        "Ana then {{open"
    );
}

#[test]
fn a_text_with_no_names_or_no_vars_is_unchanged() {
    assert_eq!(filled("plain", &[("name", "Ana")]), "plain");
    assert_eq!(filled("", &[]), "");
    assert_eq!(filled("{{name}}", &[]), "{{name}}");
    assert_eq!(filled("ñandú {{name}} ✓", &[("name", "é")]), "ñandú é ✓");
}

#[test]
fn a_value_that_looks_like_a_name_is_not_filled_again() {
    assert_eq!(filled("{{a}}", &[("a", "{{b}}"), ("b", "x")]), "{{b}}");
}

#[test]
fn the_plural_rules_of_a_language_name_its_categories() {
    let of = |lang: &str, count: u64| category_name(plurals_of(lang).unwrap().category_for(count));
    assert_eq!(of("en", 1), "one");
    assert_eq!(of("en", 2), "other");
    assert_eq!(of("en", 0), "other");
    assert_eq!(of("es", 1), "one");
    assert_eq!(of("es", 2), "other");
    assert_eq!(of("es", 1_000_000), "many");
    assert_eq!(of("ru", 2), "few");
    assert_eq!(of("ru", 5), "many");
    assert_eq!(of("ru", 21), "one");
    assert_eq!(of("ar", 0), "zero");
    assert_eq!(of("ar", 2), "two");
    assert_eq!(of("ja", 1), "other");
}

#[test]
fn every_plural_category_has_its_own_name() {
    assert_eq!(category_name(PluralCategory::Zero), "zero");
    assert_eq!(category_name(PluralCategory::One), "one");
    assert_eq!(category_name(PluralCategory::Two), "two");
    assert_eq!(category_name(PluralCategory::Few), "few");
    assert_eq!(category_name(PluralCategory::Many), "many");
    assert_eq!(category_name(PluralCategory::Other), "other");
}

#[test]
fn a_language_that_is_not_one_has_no_plural_rules() {
    assert!(plurals_of("not a language").is_none());
}

#[test]
fn a_key_with_no_plural_forms_reads_whole_for_any_count() {
    for count in [0, 1, 2, 5, 1_000_000] {
        assert_eq!(t_count("en", "core.diary.title", count, &[]), "Diary");
        assert_eq!(
            t_count("es", "core.diary.title", count, &[]),
            t("es", "core.diary.title")
        );
    }
}

#[test]
fn a_count_leaves_a_text_that_does_not_ask_for_it_as_it_is() {
    let text = t_count("en", "core.leftBehind.inFolder", 3, &[("folder", "Docs")]);
    assert_eq!(text, "in another folder (Docs)");
}

#[test]
fn a_word_said_the_same_in_both_languages_is_listed_once() {
    let said = every("core.lists.personal");
    assert_eq!(said.iter().filter(|one| **one == "Personal").count(), 1);
    assert_eq!(said[0], "Personal");
}

#[test]
fn a_word_said_in_each_language_is_listed_in_the_order_of_the_files() {
    assert!(every("core.diary.months.january").starts_with(&["January", "Enero"]));
    assert!(every("no.such.key").is_empty());
}

#[test]
fn the_assistant_notes_heading_markdown_keeps_is_the_one_the_files_write() {
    assert_eq!(
        tisty_markdown::assistant_notes(),
        crate::i18n::headings("markdown.assistantNotes")
    );
}

#[test]
fn the_notes_heading_the_code_reads_back_is_the_one_the_files_write() {
    assert!(crate::task_docs::notes().starts_with(&["## Notes", "## Notas"]));
}

#[test]
fn the_state_heading_the_code_reads_back_is_the_one_the_files_write() {
    assert!(crate::task_state::headings().starts_with(&["## State", "## Estado"]));
}

#[test]
fn a_heading_word_says_which_language_wrote_it() {
    assert_eq!(lang_saying("core.taskPage.state", "Estado"), Some("es"));
    assert_eq!(lang_saying("core.taskPage.state", "State"), Some("en"));
    assert_eq!(lang_saying("core.taskPage.state", "Nope"), None);
}

#[test]
fn a_code_in_any_form_is_known_by_its_nearest_existing_language() {
    for code in [
        "es",
        "ES",
        "es_CL.UTF-8",
        "es-419",
        "es_ES@euro",
        " es ",
        "es-Latn-MX",
    ] {
        assert_eq!(known(code), Some("es"), "{code:?}");
    }
    for code in ["en", "EN", "en_GB.UTF-8", "en-US"] {
        assert_eq!(known(code), Some("en"), "{code:?}");
    }
}

#[test]
fn a_code_with_no_existing_language_is_not_known() {
    for code in [
        "xx",
        "zh-hant-tw",
        "zh_Hant_TW",
        "pt-BR",
        "",
        "  ",
        "C",
        "POSIX",
    ] {
        assert_eq!(known(code), None, "{code:?}");
    }
}

#[test]
fn a_code_with_no_existing_language_reads_as_english() {
    for code in ["zh-hant-tw", "xx_XX.UTF-8", "", "xx"] {
        assert_eq!(lang_of(code), "en", "{code:?}");
    }
    assert_eq!(lang_of("es_CL.UTF-8"), "es");
    assert_eq!(lang_of("zh-hant-tw"), FALLBACK);
}

#[test]
fn a_language_is_named_in_itself() {
    assert_eq!(language_name("en"), Some("English"));
    assert_eq!(language_name("es"), Some("Español"));
    assert_eq!(language_name("xx"), None);
    assert_eq!(language_name("es-CL"), None);
}

#[test]
fn english_is_the_first_language() {
    assert_eq!(languages().next(), Some("en"));
    assert!(languages().any(|one| one == "es"));
}

#[test]
fn every_text_records_a_language_whose_plural_rules_exist() {
    for (code, _, said) in LOCALES {
        for (key, _, rules) in *said {
            assert!(plurals_of(rules).is_some(), "{code} {key} {rules}");
            assert!(languages().any(|one| one == *rules), "{code} {key} {rules}");
        }
    }
}

#[test]
fn a_count_on_a_key_with_no_forms_reads_the_whole_text_in_each_language() {
    for lang in ["en", "es", "es-CL", "xx"] {
        for count in [0, 1, 2, 21, 1_000_000] {
            assert_eq!(
                t_count(lang, "core.diary.title", count, &[]),
                t(lang, "core.diary.title"),
                "{lang} {count}"
            );
        }
    }
}
