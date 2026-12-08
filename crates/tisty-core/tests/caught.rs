//! The panic hook and the log listener belong to the whole process, so they live in a binary of
//! their own and are looked at in order, in one test.

use tisty_core::bug_report::{Head, Hidden, composed};
use tisty_core::witness;

fn read(at: &std::path::Path) -> String {
    std::fs::read_to_string(at).unwrap_or_default()
}

fn panics_in(name: &str, body: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name(name.to_string())
        .spawn(body)
        .unwrap()
        .join();
}

#[test]
fn a_panic_and_what_the_libraries_say_are_written_without_what_could_be_private() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("tisty.log");
    witness::keeps(at.clone(), false);
    witness::catches(witness::channel::WINDOW);

    // A message put together while running is left out, a written one is kept.
    panics_in("errands", || {
        let held = "CANARY-7f3a";
        panic!("it broke while holding {held}");
    });
    let text = read(&at);
    let panics: Vec<&str> = text
        .lines()
        .filter(|one| one.contains("panicked"))
        .collect();
    assert_eq!(panics.len(), 1, "{text}");
    let said = panics[0];
    assert!(said.contains("FATAL"), "{said}");
    assert!(said.contains("thread=errands"), "{said}");
    assert!(said.contains(witness::WITHHELD), "{said}");
    assert!(!said.contains("CANARY"), "{said}");
    let place = said
        .split("caught.rs:")
        .nth(1)
        .expect("the file")
        .to_string();
    let numbers: Vec<&str> = place
        .split(|one: char| !one.is_ascii_digit() && one != ':')
        .next()
        .unwrap()
        .split(':')
        .filter(|one| !one.is_empty())
        .collect();
    assert_eq!(numbers.len(), 2, "line and column in {said}");
    if cfg!(windows) {
        assert!(said.contains("frames=+0x"), "{said}");
    }

    panics_in("plain", || panic!("a static message"));
    let text = read(&at);
    let plain = text
        .lines()
        .rfind(|one| one.contains("panicked"))
        .expect("a second panic");
    assert!(plain.contains("a static message"), "{plain}");
    assert!(plain.contains("thread=plain"), "{plain}");

    // What the libraries say, only the ones listened to and only warnings and worse.
    tracing::warn!(target: "tao::platform_impl::windows", "a window could not be drawn");
    log::error!(target: "tauri::manager", "an asset was refused");
    log::warn!(target: "html5ever::tree_builder", "CANARY-SVG");
    log::info!(target: "tauri::manager", "nothing worth a line");
    let long = format!("one\u{7}two\nthree {}", "x".repeat(600));
    log::warn!(target: "wry::webview", "{long}");

    let text = read(&at);
    assert!(
        text.lines()
            .any(|one| one.contains("a library warned, tao::platform_impl::windows")),
        "{text}"
    );
    let failed = text
        .lines()
        .find(|one| one.contains("a library failed, tauri::manager"))
        .expect("the error");
    assert!(failed.contains("ERROR"), "{failed}");
    assert!(!text.contains("CANARY-SVG"), "{text}");
    assert!(!text.contains("nothing worth a line"), "{text}");
    let cut = text
        .lines()
        .find(|one| one.contains("a library warned, wry::webview"))
        .expect("the long one");
    assert!(cut.contains("one two three"), "{cut}");
    assert!(!cut.contains('\u{7}'), "{cut}");
    let words = cut.split("wry::webview: ").nth(1).unwrap();
    assert_eq!(words.chars().count(), 300, "{words}");

    // And the report reads all of it back.
    let now = jiff::ZonedDateTime::now();
    let report = composed(&Head::default(), &text, &now, &Hidden::default());
    let last = report
        .lines()
        .find(|one| one.starts_with("last panic:"))
        .expect("the last panic");
    assert!(last.contains("a static message"), "{last}");
    if cfg!(windows) {
        let frames = plain.split("frames=").nth(1).unwrap();
        let end = frames
            .split(' ')
            .rfind(|one| one.starts_with("+0x"))
            .unwrap();
        assert!(last.contains(end.trim_end()), "{end} not in {last}");
    }
    assert!(report.contains("library errors 1"), "{report}");
    let warned = report
        .split("library warnings ")
        .nth(1)
        .and_then(|rest| rest.split(|one: char| !one.is_ascii_digit()).next())
        .and_then(|number| number.parse::<usize>().ok())
        .expect("a count");
    assert!(warned >= 1, "{report}");
    assert!(!report.contains("CANARY"), "{report}");
}
