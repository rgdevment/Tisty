use std::path::Path;

use super::*;

#[test]
fn the_name_of_tisty_or_of_an_official_is_taken_in_every_language() {
    for name in [
        "Tisty",
        "Agents",
        "Agentes",
        "Diario",
        "Journal",
        "Idées",
        "Diagrammes",
        "Brain",
        "Visor del cerebro",
        "Brainsty",
    ] {
        assert!(passes_for_tistys(name), "{name}");
    }
}

#[test]
fn a_name_dressed_up_to_read_the_same_is_taken_too() {
    for name in [
        "TISTY",
        "T i s t y",
        "Tísty",
        "T1sty",
        "Tlsty",
        "Тіѕту",
        "Ｔｉｓｔｙ",
        "ideas",
        "Idees",
        "Diagrams!",
        "Tisty Diary",
        "Diario (Tisty)",
        "Brain-Viewer",
        "Tisty™",
        "Tisty's Diary",
        "Diary by Tisty",
        "Diario de Tisty",
        "Extension officielle Tisty",
        "Ideas (oficial)",
        "TistyDiary",
    ] {
        assert!(passes_for_tistys(name), "{name}");
    }
}

#[test]
fn a_name_that_only_mentions_tisty_or_an_official_is_free() {
    for name in [
        "Kanban board",
        "Kanban for Tisty",
        "Diary for Tisty",
        "Ideas para Tisty",
        "Kanban de Tisty",
        "Official recipes",
        "The app",
        "Dream diary",
        "Ideas for dinner",
        "Travel agents",
        "日記",
        "***",
    ] {
        assert!(!passes_for_tistys(name), "{name}");
    }
}

#[test]
fn every_official_of_this_repository_has_its_names_taken() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../core-plugins");
    let mut seen = 0;
    for entry in std::fs::read_dir(home).unwrap() {
        let plugin = entry.unwrap().path();
        if !plugin.join("manifest.json").is_file() {
            continue;
        }
        let words = std::fs::read_dir(plugin.join("locales"))
            .into_iter()
            .flatten()
            .map(|one| one.unwrap().path());
        for file in words.chain([plugin.join("manifest.json")]) {
            let said: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            if let Some(name) = said["name"].as_str() {
                assert!(passes_for_tistys(name), "{}: {name}", file.display());
                seen += 1;
            }
        }
    }
    assert!(seen > 0);
}
