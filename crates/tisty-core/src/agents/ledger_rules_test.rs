use super::*;

const GEMINI: &str = "/home/rina/.gemini/GEMINI.md";
const OTHER: &str = "/home/rina/.gemini/OTHER.md";

#[test]
fn a_line_is_marked_by_file_and_line_apart_from_the_old_mark_of_the_file() {
    let at = Path::new(GEMINI);
    let mut ledger = Ledger::fresh("machine-a");
    ledger.lead(at, Some("@shared-a.md"));

    assert!(ledger.led(at, Some("@shared-a.md")));
    assert!(!ledger.led(at, Some("@shared-b.md")));
    assert!(!ledger.led(at, None));
    assert!(!ledger.led(Path::new(OTHER), Some("@shared-a.md")));

    ledger.lead(at, None);
    assert!(ledger.led(at, None));
}

#[test]
fn unleading_takes_out_only_that_line() {
    let at = Path::new(GEMINI);
    let mut ledger = Ledger::fresh("machine-a");
    ledger.lead(at, None);
    ledger.lead(at, Some("@shared-a.md"));
    ledger.lead(at, Some("@shared-b.md"));

    ledger.unlead(at, "@shared-a.md");
    assert!(!ledger.led(at, Some("@shared-a.md")));
    assert!(ledger.led(at, Some("@shared-b.md")));
    assert!(ledger.led(at, None));
}

#[test]
fn forgetting_a_file_takes_out_the_old_mark_and_every_line_of_it_and_no_other_file() {
    let at = Path::new(GEMINI);
    let longer = Path::new("/home/rina/.gemini/GEMINI.md2");
    let mut ledger = Ledger::fresh("machine-a");
    ledger.lead(at, None);
    ledger.lead(at, Some("@shared-a.md"));
    ledger.lead(at, Some("@shared-b.md"));
    ledger.lead(longer, None);
    ledger.lead(longer, Some("@shared-a.md"));
    ledger.lead(Path::new(OTHER), Some("@shared-a.md"));

    ledger.forget(at);
    assert!(!ledger.led(at, None));
    assert!(!ledger.led(at, Some("@shared-a.md")));
    assert!(!ledger.led(at, Some("@shared-b.md")));
    assert!(ledger.led(longer, None));
    assert!(ledger.led(longer, Some("@shared-a.md")));
    assert!(ledger.led(Path::new(OTHER), Some("@shared-a.md")));
}

#[test]
fn the_marks_of_each_line_are_kept_and_read_back() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new(GEMINI);
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.lead(at, None);
    ledger.lead(at, Some("@shared-a.md"));
    ledger.keep(data.path()).unwrap();

    let again = Ledger::open(data.path(), "machine-a");
    assert!(again.led(at, None));
    assert!(again.led(at, Some("@shared-a.md")));
    assert!(!again.led(at, Some("@shared-b.md")));
}

#[test]
fn a_ledger_from_an_earlier_build_with_the_mark_of_the_file_reads_as_the_old_line() {
    let data = tempfile::tempdir().unwrap();
    let folder = data.path().join("agents");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("ledger.json"),
        format!(r#"{{"machine":"machine-a","consented":true,"led":["{GEMINI}"]}}"#),
    )
    .unwrap();

    let ledger = Ledger::open(data.path(), "machine-a");
    assert!(ledger.led(Path::new(GEMINI), None));
    assert!(!ledger.led(Path::new(GEMINI), Some("@shared-a.md")));
    assert!(!ledger.rule_taken("a-0001"));
}

#[test]
fn a_global_rule_is_applied_for_this_computer_alone_and_kept() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    assert!(!ledger.rule_taken("a-0001"));

    ledger.take_rule("a-0001", true);
    assert!(ledger.rule_taken("a-0001"));
    assert!(!ledger.rule_taken("a-0002"));
    ledger.keep(data.path()).unwrap();

    assert!(Ledger::open(data.path(), "machine-a").rule_taken("a-0001"));
    assert!(!Ledger::open(data.path(), "machine-b").rule_taken("a-0001"));

    ledger.take_rule("a-0001", false);
    assert!(!ledger.rule_taken("a-0001"));
    ledger.keep(data.path()).unwrap();
    assert!(!Ledger::open(data.path(), "machine-a").rule_taken("a-0001"));
}
