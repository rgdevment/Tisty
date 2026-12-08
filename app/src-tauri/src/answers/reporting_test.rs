use super::{headed, hiding, named, synced};
use tisty_core::config::{CloudAt, Sync};

#[test]
fn a_report_is_named_after_its_day_as_plain_text() {
    let now: jiff::ZonedDateTime = "2026-12-08T23:59:00-03:00[America/Santiago]"
        .parse()
        .unwrap();
    assert_eq!(named(&now), "tisty-report-2026-12-08.txt");
}

#[test]
fn how_a_machine_syncs_is_said_by_kind_alone() {
    let cloud = Sync::Cloud(CloudAt {
        provider: "onedrive".into(),
        account: "account-canary".into(),
        email: "canary@example.com".into(),
    });
    assert_eq!(synced(Some(&cloud)), "cloud OneDrive");
    let folder = Sync::Folder(r"D:\Canary\Shared".into());
    assert_eq!(synced(Some(&folder)), "a shared folder");
    assert_eq!(synced(None), "none");
}

#[test]
fn nothing_the_person_wrote_reaches_the_report() {
    use tisty_core::event::{DocAdd, ListAdd, LogAdd, TaskAdd};
    use tisty_core::{Op, Tag};

    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut session = crate::Session::at(paths).unwrap();

    let list = ulid::Ulid::generate();
    let task = ulid::Ulid::generate();
    session
        .commit(Op::ListAdd {
            id: list,
            d: ListAdd {
                name: "CanaryList".into(),
                order: "a".into(),
                color: None,
            },
        })
        .unwrap();
    let mut added = TaskAdd::new("CanaryTitle pay the canary bill", "a");
    added.list = Some(list);
    added.tags = vec![Tag::new("canarytag").unwrap()];
    session.commit(Op::TaskAdd { id: task, d: added }).unwrap();
    session
        .commit(Op::TaskLog {
            id: task,
            d: LogAdd::new(ulid::Ulid::generate(), "CanaryJournal entry"),
        })
        .unwrap();
    let body = "# CanaryDocTitle\n\nCanaryDocBody about canary secrets\n";
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body).unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: DocAdd {
                file: made.id.clone(),
                order: "a".into(),
                ..Default::default()
            },
        })
        .unwrap();
    let shared = tmp.path().join("CanaryShared");
    session.config.sync = Some(Sync::Folder(shared.clone()));

    let bound = crate::quick_keys::Bound::new(None, None);
    let head = headed(&session, &bound);
    let hidden = hiding(&session);
    let logs = format!(
        "2026-12-08 10:00:00.000-03:00  w 4242    WARN   sync      folder unreachable  at=\"{}\"\n",
        shared.join("store").display()
    );
    let now: jiff::ZonedDateTime = "2026-12-08T12:00:00-03:00[America/Santiago]"
        .parse()
        .unwrap();
    let text = tisty_core::bug_report::composed(&head, &logs, &now, &hidden);

    assert!(text.contains("1 lists") || text.contains("lists"), "{text}");
    assert!(text.contains("<folder>"), "{text}");
    assert!(!text.to_lowercase().contains("canary"), "{text}");
}

#[test]
fn a_report_saved_without_its_kind_is_saved_as_text() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("bug");
    super::keep_report(at.display().to_string(), "Tisty report, format 1\n".into()).unwrap();
    assert!(tmp.path().join("bug.txt").exists());
    assert!(!at.exists());
}
