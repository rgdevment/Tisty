use super::{NAMED, joined, page, ticks, toast, urgent_on};
use crate::booking::Ring;

const TASK: &str = "01KA7B3VJ9RZ0Q8M5N2X4Y6W1T";

fn ring(title: &str, when: &str) -> Ring {
    Ring {
        task: TASK.to_string(),
        at: when.parse().unwrap(),
        heading: "Recordatorio".to_string(),
        title: title.to_string(),
        heard: true,
        urgent: false,
    }
}

#[test]
fn a_title_with_markup_stays_text_in_the_toast() {
    let page = toast(&ring("pan & <queso> \"rico\"", "2026-08-12T13:00:00Z"));

    assert!(
        page.contains("pan &amp; &lt;queso&gt; &quot;rico&quot;"),
        "{page}"
    );
    assert!(!page.contains("<queso>"));
}

#[test]
fn the_toast_opens_its_task_through_the_tisty_address() {
    let page = toast(&ring("comprar pan", "2026-08-12T13:00:00Z"));

    assert!(page.contains(r#"launch="tisty://task?id=01KA7B3VJ9RZ0Q8M5N2X4Y6W1T""#));
    assert!(page.contains(r#"activationType="protocol""#));
}

#[test]
fn a_muted_chime_books_a_silent_toast() {
    let mut quiet = ring("comprar pan", "2026-08-12T13:00:00Z");
    quiet.heard = false;

    assert!(toast(&quiet).contains(r#"<audio silent="true"/>"#));
    assert!(!toast(&ring("comprar pan", "2026-08-12T13:00:00Z")).contains("<audio"));
}

#[test]
fn windows_reads_the_toast_whatever_the_title_holds() {
    joined();
    for title in [
        "comprar pan",
        "pan & <queso> \"rico\" 'ya'",
        "comprar\u{1}pan",
        "café ☕ 🍞",
    ] {
        let mut quiet = ring(title, "2026-08-12T13:00:00Z");
        quiet.heard = false;
        assert!(
            page(&ring(title, "2026-08-12T13:00:00Z")).is_ok(),
            "{title}"
        );
        assert!(page(&quiet).is_ok(), "{title}");
    }
}

#[test]
fn an_important_reminder_is_an_urgent_toast_windows_reads() {
    joined();
    let mut important = ring("tomar la pastilla", "2026-08-12T13:00:00Z");
    important.urgent = true;

    assert!(toast(&important).contains(r#"scenario="urgent""#));
    assert!(!toast(&ring("comprar pan", "2026-08-12T13:00:00Z")).contains("scenario"));
    assert!(page(&important).is_ok());
}

#[test]
fn important_toasts_come_with_the_build_microsoft_names() {
    assert!(!urgent_on(19_045));
    assert!(!urgent_on(22_000));
    assert!(urgent_on(22_546));
    assert!(urgent_on(26_100));
}

#[test]
fn the_page_tisty_opens_is_the_notifications_one() {
    assert_eq!(
        crate::booking::settings_page(),
        Some("ms-settings:notifications")
    );
}

#[test]
fn a_title_with_control_characters_still_makes_a_toast() {
    let page = toast(&ring("comprar\u{1}pan", "2026-08-12T13:00:00Z"));

    assert!(page.contains("comprarpan"));
}

#[test]
fn windows_counts_its_time_from_1601_in_tenths_of_a_microsecond() {
    assert_eq!(
        ticks(jiff::Timestamp::UNIX_EPOCH).UniversalTime,
        116_444_736_000_000_000
    );
}

#[test]
fn the_name_toasts_go_out_under_is_the_app_s_own() {
    let config = include_str!("../../../tauri.conf.json");

    assert!(config.contains(&format!("\"identifier\": \"{NAMED}\"")));
}
