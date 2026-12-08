use super::*;

#[test]
fn waiting_on_another_process_renewing_is_busy_and_never_the_providers_limit() {
    let wait = Duration::from_secs(30);

    let judged = judge(Hitch::Busy { wait }, "drive");

    assert!(
        matches!(judged, Judged::Pause(Reason::Busy, Some(then), None) if then == wait),
        "a lock on this machine was told as the provider holding Tisty back"
    );
}

#[test]
fn a_provider_out_of_reach_pauses_saying_what_stood_in_the_way() {
    for cause in [Cause::Blocked, Cause::Filtered, Cause::Slow] {
        let judged = judge(Hitch::Unreachable(Some(cause), "said".into()), "drive");

        assert!(
            matches!(judged, Judged::Pause(Reason::Offline, None, Some(kind)) if kind == cause),
            "{cause:?} was lost on the way to the pause"
        );
    }
    assert!(matches!(
        judge(Hitch::Troubled("503".into()), "drive"),
        Judged::Pause(Reason::Troubled, None, None)
    ));
}

static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn said_while_judging(hitch: Hitch) -> String {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("tisty.log");
    tisty_core::witness::keeps(at.clone(), true);

    let _ = judge(hitch, "drive");

    std::fs::read_to_string(&at).unwrap_or_default()
}

#[test]
fn a_file_the_provider_never_found_or_found_changed_leaves_no_name_in_the_log() {
    for hitch in [
        Hitch::Missing("docs/CANARIO.md".into()),
        Hitch::Changed("docs/CANARIO.md".into()),
    ] {
        let diary = said_while_judging(hitch);

        assert!(
            diary.contains("a cloud round stopped on what the provider answered"),
            "{diary}"
        );
        assert!(diary.contains("net=4xx"), "{diary}");
        assert!(!diary.contains("CANARIO"), "{diary}");
    }
}

#[test]
fn a_provider_that_took_too_long_is_put_off_with_a_timeout() {
    let diary = said_while_judging(Hitch::Unreachable(Some(Cause::Slow), "timed out".into()));

    assert!(diary.contains("a cloud round was put off"), "{diary}");
    assert!(diary.contains("net=timeout"), "{diary}");
    assert!(diary.contains("kind=unreachable"), "{diary}");
}

#[test]
fn a_provider_that_failed_on_its_side_says_what_it_said_with_a_5xx() {
    let diary = said_while_judging(Hitch::Troubled("503 try later".into()));

    assert!(diary.contains("net=5xx"), "{diary}");
    assert!(diary.contains("503 try later"), "{diary}");
}
