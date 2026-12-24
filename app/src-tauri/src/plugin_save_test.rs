use std::collections::BTreeMap;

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

fn code<T: std::fmt::Debug>(answer: Answer<T>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn a_name_is_a_name_and_never_a_place() {
    assert_eq!(named("chart", SaveKind::Png), "chart.png");
    assert_eq!(named("a/b\\c", SaveKind::Png), "abc.png");
    assert_eq!(named("..\\..\\evil", SaveKind::Txt), "evil.txt");
    assert_eq!(named("C:\\x", SaveKind::Txt), "Cx.txt");
    for one in ['*', '?', '"', '<', '>', '|', ':'] {
        assert_eq!(named(&format!("a{one}b"), SaveKind::Md), "ab.md");
    }
}

#[test]
fn control_and_reordering_characters_are_dropped() {
    assert_eq!(named("a\u{0}b\nc\td\u{7f}", SaveKind::Csv), "abcd.csv");
    assert_eq!(named("gnp\u{202e}.exe", SaveKind::Png), "gnp.exe.png");
    assert_eq!(
        named("a\u{200b}b\u{feff}c\u{2066}d", SaveKind::Svg),
        "abcd.svg"
    );
}

#[test]
fn dots_and_spaces_at_the_ends_go_and_nothing_left_gets_a_name() {
    assert_eq!(named("  ..report. . ", SaveKind::Txt), "report.txt");
    assert_eq!(named("a b", SaveKind::Txt), "a b.txt");
    assert_eq!(named("...", SaveKind::Png), "Tisty.png");
    assert_eq!(named("", SaveKind::Jpg), "Tisty.jpg");
    assert_eq!(named("   ", SaveKind::Md), "Tisty.md");
    assert_eq!(named("/\\:*?", SaveKind::Svg), "Tisty.svg");
    assert_eq!(named("\u{202e}\u{0}", SaveKind::Csv), "Tisty.csv");
}

#[test]
fn a_long_name_is_cut_by_characters_not_bytes() {
    let long = "a".repeat(500);
    assert_eq!(
        named(&long, SaveKind::Png),
        format!("{}.png", "a".repeat(LONGEST_NAME))
    );
    let wide = "é".repeat(500);
    assert_eq!(
        named(&wide, SaveKind::Png),
        format!("{}.png", "é".repeat(LONGEST_NAME))
    );
    let cut_to_dots = format!("{}{}", "a".repeat(LONGEST_NAME), ".".repeat(10));
    assert_eq!(
        named(&cut_to_dots, SaveKind::Txt),
        format!("{}.txt", "a".repeat(LONGEST_NAME))
    );
}

#[test]
fn an_ending_is_the_kind_in_any_case_and_jpeg_counts_as_jpg() {
    assert!(ends_in(Path::new("a.png"), SaveKind::Png));
    assert!(ends_in(Path::new("a.PNG"), SaveKind::Png));
    assert!(ends_in(Path::new("dir/a.Md"), SaveKind::Md));
    assert!(ends_in(Path::new("a.jpg"), SaveKind::Jpg));
    assert!(ends_in(Path::new("a.jpeg"), SaveKind::Jpg));
    assert!(ends_in(Path::new("a.JPEG"), SaveKind::Jpg));
    assert!(!ends_in(Path::new("a.jpg"), SaveKind::Png));
    assert!(!ends_in(Path::new("a.jpeg"), SaveKind::Png));
    assert!(!ends_in(Path::new("a"), SaveKind::Png));
    assert!(!ends_in(Path::new("png"), SaveKind::Png));
    assert!(!ends_in(Path::new("a.png.exe"), SaveKind::Png));
    assert!(!ends_in(Path::new("a."), SaveKind::Png));
}

#[test]
fn a_name_with_the_right_ending_is_overwritten() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("chart.png");
    std::fs::write(&at, b"old").unwrap();

    written(at.clone(), SaveKind::Png, b"new").unwrap();

    assert_eq!(std::fs::read(&at).unwrap(), b"new");
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_jpeg_ending_is_kept_for_a_jpg_and_overwritten() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("photo.jpeg");
    std::fs::write(&at, b"old").unwrap();

    written(at.clone(), SaveKind::Jpg, b"new").unwrap();

    assert_eq!(std::fs::read(&at).unwrap(), b"new");
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_new_file_with_the_right_ending_is_created() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("fresh.csv");

    written(at.clone(), SaveKind::Csv, b"a,b").unwrap();

    assert_eq!(std::fs::read(at).unwrap(), b"a,b");
}

#[test]
fn a_wrong_ending_gets_the_true_one_after_it() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("notes.docx");

    written(at.clone(), SaveKind::Txt, b"words").unwrap();

    assert!(!at.exists());
    assert_eq!(
        std::fs::read(folder.path().join("notes.docx.txt")).unwrap(),
        b"words"
    );
}

#[test]
fn a_wrong_ending_never_overwrites_a_file_already_there() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("report.doc");
    let taken = folder.path().join("report.doc.png");
    std::fs::write(&taken, b"precious").unwrap();

    let failed = written(at, SaveKind::Png, b"new").unwrap_err();

    assert_eq!(failed.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read(&taken).unwrap(), b"precious");
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_name_without_an_ending_gets_the_true_one() {
    let folder = tempfile::tempdir().unwrap();

    written(folder.path().join("plain"), SaveKind::Md, b"# t").unwrap();

    assert_eq!(
        std::fs::read(folder.path().join("plain.md")).unwrap(),
        b"# t"
    );
}

#[test]
fn a_folder_that_is_missing_is_an_error_and_not_a_new_folder() {
    let folder = tempfile::tempdir().unwrap();

    assert!(
        written(
            folder.path().join("gone").join("a.png"),
            SaveKind::Png,
            b"x"
        )
        .is_err()
    );
    assert!(!folder.path().join("gone").exists());
}

#[test]
fn a_plugin_saves_only_with_its_grant_and_while_open() {
    let approved = Approved::default();
    assert!(approved.open(record("granted", &[PERMISSION])));
    assert!(approved.open(record("bare", &["ui.open"])));

    assert!(may_save(&approved, "granted").is_ok());
    assert_eq!(code(may_save(&approved, "bare")), "stopped");
    assert_eq!(code(may_save(&approved, "unknown")), "stopped");

    approved.close("granted");
    assert_eq!(code(may_save(&approved, "granted")), "stopped");
}

#[test]
fn a_grant_taken_back_while_open_is_not_honoured() {
    let approved = Approved::default();
    approved.open(record("p", &[PERMISSION]));
    assert!(may_save(&approved, "p").is_ok());

    approved.renew(record("p", &[]));

    assert_eq!(code(may_save(&approved, "p")), "stopped");
}

#[test]
fn the_permission_is_the_one_the_table_knows() {
    assert_eq!(PERMISSION, "ui.save");
    assert!(tisty_plugin::permission::rule_of(PERMISSION).is_some());
}

#[test]
fn a_second_dialog_waits_for_the_first_and_the_next_one_may_open_after() {
    let first = Alone::now().expect("nobody is asking");
    assert!(Alone::now().is_none());
    drop(first);

    let again = Alone::now().expect("the first is closed");
    drop(again);
    assert!(Alone::now().is_some());
}

#[test]
fn a_refused_second_dialog_leaves_the_first_one_holding_the_place() {
    let first = Alone::now().expect("nobody is asking");
    assert!(Alone::now().is_none());
    assert!(Alone::now().is_none());
    drop(first);
}
