use super::*;

#[test]
fn a_ledger_starts_without_consent_and_with_every_assistant_on() {
    let ledger = Ledger::fresh("machine-a");
    assert!(!ledger.consented());
    assert!(ledger.syncs("claude-code"));
}

#[test]
fn what_this_computer_decided_is_read_back_here() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.turn("codex", false);
    ledger.settle(Path::new("/home/rina/.claude/CLAUDE.md"), b"# Rules\n");
    ledger.keep(data.path()).unwrap();

    let again = Ledger::open(data.path(), "machine-a");
    assert_eq!(again, ledger);
    assert!(!again.syncs("codex"));
    assert!(again.syncs("claude-code"));
    assert_eq!(
        again.written(Path::new("/home/rina/.claude/CLAUDE.md")),
        Some(crate::attach::printed(b"# Rules\n").as_str())
    );
}

#[test]
fn a_ledger_copied_to_another_computer_grants_nothing_there() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.settle(Path::new("/home/rina/.claude/CLAUDE.md"), b"# Rules\n");
    ledger.keep(data.path()).unwrap();

    let elsewhere = Ledger::open(data.path(), "machine-b");
    assert!(!elsewhere.consented());
    assert_eq!(
        elsewhere.written(Path::new("/home/rina/.claude/CLAUDE.md")),
        None
    );
}

#[test]
fn turning_the_whole_folder_off_stops_every_assistant() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.turn_all(false);
    assert!(!ledger.syncs("claude-code"));
    ledger.turn_all(true);
    assert!(ledger.syncs("claude-code"));
}

#[test]
fn the_ledger_lives_outside_everything_sync_and_backups_carry() {
    let data = tempfile::tempdir().unwrap();
    Ledger::fresh("machine-a").keep(data.path()).unwrap();
    let carried = crate::backup::CARRIED;
    let first = data.path().join("agents").join("ledger.json");
    assert!(first.exists());
    assert!(!carried.contains(&"agents"));
}

#[test]
fn a_computer_that_cannot_name_itself_never_counts_as_consented() {
    let mut ledger = Ledger::fresh("");
    ledger.consent(true);
    assert!(!ledger.consented());
}

#[test]
fn what_this_computer_chose_and_applied_is_kept_and_read_back() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/CLAUDE.md");
    let mut ledger = Ledger::fresh("machine-a");
    ledger.take("a-0001", true);
    ledger.take("a-0002", false);
    assert!(ledger.taken_all(["a-0003"]));
    assert!(
        !ledger.taken_all(["a-0003"]),
        "taking it again changes nothing"
    );
    ledger.settle(at, b"# Rules\n");
    assert!(ledger.unproven(at));
    ledger.applied_to(at, ["a-0001".to_string()]);
    ledger.keep(data.path()).unwrap();

    let again = Ledger::open(data.path(), "machine-a");
    assert!(again.took("a-0001") && again.took("a-0003"));
    assert!(again.left("a-0002") && !again.took("a-0002"));
    assert!(!again.unproven(at));
    assert_eq!(again.applied_at(at).collect::<Vec<_>>(), ["a-0001"]);
    assert_eq!(again.applied().into_iter().collect::<Vec<_>>(), ["a-0001"]);

    let mut changed = again.clone();
    changed.take("a-0002", true);
    assert!(changed.took("a-0002") && !changed.left("a-0002"));
}

#[test]
fn a_file_forgotten_is_no_longer_answered_for_and_the_line_mark_reads_back() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/rules/style.md");
    let gemini = Path::new("/home/rina/.gemini/GEMINI.md");
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.settle(at, b"Style.\n");
    ledger.applied_to(at, ["a-0001".to_string()]);
    ledger.lead(gemini, None);
    ledger.keep(data.path()).unwrap();

    let mut again = Ledger::open(data.path(), "machine-a");
    assert!(again.led(gemini, None));
    assert_eq!(
        again.written_files().map(|(at, _)| at).collect::<Vec<_>>(),
        [at]
    );
    again.forget(at);
    assert!(again.written(at).is_none());
    assert_eq!(again.applied_at(at).count(), 0);
    assert!(again.took("a-0001"));
    again.forget(gemini);
    assert!(!again.led(gemini, None));
}

#[test]
fn a_ledger_from_an_earlier_build_reads_without_the_line_mark() {
    let data = tempfile::tempdir().unwrap();
    let folder = data.path().join("agents");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("ledger.json"),
        r#"{"machine":"machine-a","consented":true}"#,
    )
    .unwrap();
    let ledger = Ledger::open(data.path(), "machine-a");
    assert!(ledger.consented());
    assert!(!ledger.led(Path::new("/home/rina/.gemini/GEMINI.md"), None));
}

#[test]
fn a_document_marked_to_wait_stays_marked_until_the_person_applies_or_leaves_it() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    assert!(ledger.wait_all(["rule", "skill"]));
    assert!(!ledger.wait_all(["rule"]), "marking again changes nothing");
    ledger.keep(data.path()).unwrap();

    let mut again = Ledger::open(data.path(), "machine-a");
    assert!(again.waits("rule") && again.waits("skill"));
    again.take("rule", true);
    again.take("skill", false);
    assert!(!again.waits("rule") && !again.waits("skill"));
}

#[test]
fn only_this_computers_own_ledger_is_handed_back_to_be_written() {
    let data = tempfile::tempdir().unwrap();
    assert_eq!(
        Ledger::mine(data.path(), "machine-a"),
        Some(Ledger::fresh("machine-a"))
    );
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.keep(data.path()).unwrap();

    assert_eq!(Ledger::mine(data.path(), "machine-a"), Some(ledger));
    assert_eq!(Ledger::mine(data.path(), "machine-b"), None);
}

#[test]
fn tistys_own_skills_have_their_switch_and_never_count_as_a_document_taken() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    assert!(!ledger.tisty_skills());
    ledger.take_tisty_skills(true);
    let at = Path::new("/home/rina/.claude/skills/tisty/SKILL.md");
    ledger.applied_to(at, ["tisty:skill/tisty/SKILL.md".to_string()]);
    assert!(!ledger.taken_all(["tisty:skill/tisty-catch-up/SKILL.md"]));
    assert!(ledger.taken_all(["dev_here-0001"]));
    assert!(!ledger.took("tisty:skill/tisty/SKILL.md"));
    assert!(ledger.took("dev_here-0001"));
    assert_eq!(
        ledger.applied_at(at).collect::<Vec<_>>(),
        ["tisty:skill/tisty/SKILL.md"]
    );
    ledger.keep(data.path()).unwrap();
    assert!(Ledger::open(data.path(), "machine-a").tisty_skills());
    assert!(!Ledger::open(data.path(), "machine-b").tisty_skills());
}

#[test]
fn a_ledger_from_before_tistys_own_skills_reads_with_them_off() {
    let ledger: Ledger =
        serde_json::from_str(r#"{"machine":"machine-a","consented":true}"#).unwrap();
    assert!(ledger.consented());
    assert!(!ledger.tisty_skills());
}

#[test]
fn a_file_the_person_let_stay_is_kept_here_alone_until_tisty_writes_it_or_forgets_it() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/skills/voice/SKILL.md");
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.settle(at, b"Speak plainly.\n");
    assert!(!ledger.stays(at));
    ledger.stay(at);
    ledger.keep(data.path()).unwrap();
    assert!(Ledger::open(data.path(), "machine-a").stays(at));
    assert!(
        !Ledger::open(data.path(), "machine-b").stays(at),
        "the mark is this computer's, never another's"
    );

    ledger.settle(at, b"Speak plainly again.\n");
    assert!(!ledger.stays(at), "written again, it is Tisty's once more");
    ledger.stay(at);
    ledger.forget(at);
    assert!(!ledger.stays(at));
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn a_file_left_under_one_spelling_is_left_under_every_spelling_the_file_system_folds() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.stay(Path::new("/home/rina/.claude/skills/Voice/SKILL.md"));
    assert!(ledger.stays(Path::new("/home/rina/.claude/skills/voice/SKILL.md")));
    ledger.settle(Path::new("/home/rina/.claude/skills/voice/SKILL.md"), b"x");
    assert!(!ledger.stays(Path::new("/home/rina/.claude/skills/Voice/SKILL.md")));
}

#[test]
fn two_spellings_are_one_file_only_where_the_file_system_folds_them() {
    let (upper, lower) = (
        Path::new("/home/rina/.claude/skills/Voice/SKILL.md"),
        Path::new("/home/rina/.claude/skills/voice/SKILL.md"),
    );
    assert!(crate::agents::same_file(lower, lower));
    assert_eq!(
        crate::agents::same_file(upper, lower),
        cfg!(any(windows, target_os = "macos"))
    );
}

#[test]
fn a_choice_is_kept_per_place_and_replaced_by_the_next() {
    let mut ledger = Ledger::fresh("machine-a");
    assert_eq!(ledger.chosen("/h/CLAUDE.md"), None);
    ledger.choose("/h/CLAUDE.md", "doc-a", ["doc-b".to_string()]);
    assert_eq!(ledger.chosen("/h/CLAUDE.md"), Some("doc-a"));
    ledger.choose("/h/CLAUDE.md", "doc-b", ["doc-a".to_string()]);
    assert_eq!(ledger.chosen("/h/CLAUDE.md"), Some("doc-b"));
    assert_eq!(ledger.chosen("/h/other.md"), None);
}

#[test]
fn a_choice_covers_only_the_sides_it_was_made_over_and_the_next_choice_replaces_them() {
    let mut ledger = Ledger::fresh("machine-a");
    assert!(!ledger.chosen_over("/h/CLAUDE.md", "doc-b"));
    ledger.choose("/h/CLAUDE.md", "doc-a", ["doc-b".to_string()]);
    assert!(ledger.chosen_over("/h/CLAUDE.md", "doc-b"));
    assert!(!ledger.chosen_over("/h/CLAUDE.md", "doc-c"));
    assert!(!ledger.chosen_over("/h/other.md", "doc-b"));
    ledger.choose("/h/CLAUDE.md", "doc-b", ["doc-a".to_string()]);
    assert!(ledger.chosen_over("/h/CLAUDE.md", "doc-a"));
    assert!(!ledger.chosen_over("/h/CLAUDE.md", "doc-b"));
}

#[test]
fn what_a_choice_was_made_over_is_kept_and_a_ledger_without_it_still_loads() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.choose("/h/CLAUDE.md", "doc-a", ["doc-b".to_string()]);
    ledger.keep(data.path()).unwrap();
    let again = Ledger::open(data.path(), "machine-a");
    assert!(again.chosen_over("/h/CLAUDE.md", "doc-b"));

    let old: Ledger = serde_json::from_str(
        r#"{"machine":"machine-a","consented":true,"chosen":{"/h/CLAUDE.md":"doc-a"}}"#,
    )
    .unwrap();
    assert_eq!(old.chosen("/h/CLAUDE.md"), Some("doc-a"));
    assert!(!old.chosen_over("/h/CLAUDE.md", "doc-b"));
}

#[test]
fn a_choice_touches_neither_what_was_taken_nor_what_was_left() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.take("doc-a", true);
    ledger.take("doc-b", false);
    ledger.choose("/h/CLAUDE.md", "doc-a", ["doc-b".to_string()]);
    assert!(ledger.took("doc-a") && ledger.left("doc-b"));
    assert!(!ledger.waits("doc-a"));
}

#[test]
fn words_let_in_here_are_kept_by_document_and_say_whether_they_changed() {
    let mut ledger = Ledger::fresh("machine-a");
    assert_eq!(ledger.let_in_words("doc-a"), None);
    assert!(ledger.let_in("doc-a", "p1"), "the first time is news");
    assert!(
        !ledger.let_in("doc-a", "p1"),
        "the same words again are not"
    );
    assert!(ledger.let_in("doc-a", "p2"));
    assert_eq!(ledger.let_in_words("doc-a"), Some("p2"));
    assert_eq!(ledger.let_in_words("doc-b"), None);
}

#[test]
fn a_file_of_several_documents_is_mixed_and_one_of_one_is_not() {
    let mut ledger = Ledger::fresh("machine-a");
    let at = Path::new("/home/rina/.claude/CLAUDE.md");
    assert!(!ledger.mixed(at));
    ledger.applied_to(at, ["doc-a".to_string()]);
    assert!(!ledger.mixed(at));
    ledger.applied_to(at, ["doc-a".to_string(), "doc-b".to_string()]);
    assert!(ledger.mixed(at));
}

#[test]
fn homing_is_kept_and_read_back_and_is_done_when_the_set_is_empty() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    assert!(!ledger.homed());
    assert_eq!(ledger.homing(), None);
    ledger.home_all(["doc-a".to_string(), "doc-b".to_string()].into());
    assert!(!ledger.homed());
    ledger.choose("/h/CLAUDE.md", "doc-a", ["doc-b".to_string()]);
    ledger.let_in("doc-a", "p1");
    ledger.keep(data.path()).unwrap();

    let mut again = Ledger::open(data.path(), "machine-a");
    assert_eq!(again, ledger);
    again.went_home("doc-a");
    assert!(!again.homed());
    assert_eq!(again.homing().map(BTreeSet::len), Some(1));
    again.went_home("doc-b");
    again.went_home("doc-b");
    assert!(again.homed());
}

#[test]
fn an_empty_set_to_home_is_homed_at_once() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.home_all(BTreeSet::new());
    assert!(ledger.homed());
}

#[test]
fn nothing_goes_home_before_the_set_is_known() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.went_home("doc-a");
    assert_eq!(ledger.homing(), None);
    assert!(!ledger.homed());
}

#[test]
fn a_ledger_from_before_computers_reads_without_the_new_fields() {
    let data = tempfile::tempdir().unwrap();
    let folder = data.path().join("agents");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("ledger.json"),
        r#"{"machine":"machine-a","consented":true,"applied":{"/h/CLAUDE.md":["doc-a","doc-b"]},"left":["doc-c"]}"#,
    )
    .unwrap();
    let ledger = Ledger::open(data.path(), "machine-a");
    assert!(ledger.consented());
    assert!(!ledger.homed());
    assert!(ledger.left("doc-c"));
    assert!(ledger.mixed(Path::new("/h/CLAUDE.md")));
    assert_eq!(ledger.chosen("/h/CLAUDE.md"), None);
    assert_eq!(ledger.let_in_words("doc-a"), None);
}

fn hook_yes(name: &str, print: &str) -> HookYes {
    HookYes {
        print: print.into(),
        name: name.into(),
        script: "sum".into(),
        event: "stop".into(),
        tools: "any".into(),
        timeout: 5,
        agents: vec!["codex".into()],
    }
}

#[test]
fn a_hooks_yes_is_kept_found_by_file_or_name_and_dropped() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.register_hook("file-1", hook_yes("a.sh", "p1"));
    ledger.register_hook("file-2", hook_yes("a.sh.py", "p2"));
    ledger.keep(data.path()).unwrap();

    let mut again = Ledger::open(data.path(), "machine-a");
    assert_eq!(again.hook_yes("file-1").unwrap().print, "p1");
    assert_eq!(again.hook_named("a.sh.py").unwrap().0, "file-2");
    assert_eq!(again.hook_named("a.sh").unwrap().0, "file-1");
    assert_eq!(again.hook_named("a"), None);
    assert_eq!(again.hooks().count(), 2);
    assert_eq!(again.drop_hook("file-1").unwrap().name, "a.sh");
    assert_eq!(again.drop_hook("file-1"), None);
    assert_eq!(again.hook_yes("file-1"), None);
}

#[test]
fn registering_a_hook_again_replaces_its_yes() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.register_hook("file-1", hook_yes("a.sh", "old"));
    ledger.register_hook("file-1", hook_yes("a.sh", "new"));
    assert_eq!(ledger.hooks().count(), 1);
    assert_eq!(ledger.hook_yes("file-1").unwrap().print, "new");
}

#[test]
fn a_hooks_yes_never_travels_to_another_computer() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.register_hook("file-1", hook_yes("a.sh", "p1"));
    ledger.keep(data.path()).unwrap();
    assert_eq!(Ledger::open(data.path(), "machine-b").hooks().count(), 0);
}

fn ledger_files(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(super::super::folder(data))
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("ledger"))
        .collect();
    names.sort();
    names
}

#[test]
fn a_distro_ledger_keeps_to_its_own_file_and_never_touches_this_computers() {
    let data = tempfile::tempdir().unwrap();
    let mut mine = Ledger::fresh("machine-a");
    mine.consent(true);
    mine.keep(data.path()).unwrap();
    let at = super::super::folder(data.path()).join("ledger.json");
    let before = std::fs::read(&at).unwrap();

    let mut distro = Ledger::of_distro(data.path(), "machine-a", "{ABC-12}").unwrap();
    assert!(!distro.consented());
    distro.take_tisty_skills(true);
    distro.keep(data.path()).unwrap();

    assert_eq!(std::fs::read(&at).unwrap(), before);
    assert_eq!(
        ledger_files(data.path()),
        ["ledger.json", "ledger.wsl.abc-12.json"]
    );
    let again = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    assert!(again.tisty_skills() && !again.consented());
    let windows = Ledger::open(data.path(), "machine-a");
    assert!(windows.consented() && !windows.tisty_skills());
}

#[test]
fn two_distros_keep_their_own_consent() {
    let data = tempfile::tempdir().unwrap();
    let mut one = Ledger::of_distro(data.path(), "machine-a", "aa-01").unwrap();
    one.consent(true);
    one.keep(data.path()).unwrap();
    let other = Ledger::of_distro(data.path(), "machine-a", "bb-02").unwrap();
    assert!(!other.consented());
    assert!(
        Ledger::of_distro(data.path(), "machine-a", "aa-01")
            .unwrap()
            .consented()
    );
}

#[test]
fn a_distro_ledger_needs_a_registry_id_and_a_computer_name() {
    let data = tempfile::tempdir().unwrap();
    for id in ["", "a/b", "..", "Ubuntu", "{}", r"ab\cd"] {
        assert!(
            Ledger::of_distro(data.path(), "machine-a", id).is_none(),
            "{id:?}"
        );
    }
    assert!(Ledger::of_distro(data.path(), "", "abc-12").is_none());
    let mut braced = Ledger::of_distro(data.path(), "machine-a", "{ABC-12}").unwrap();
    braced.consent(true);
    braced.keep(data.path()).unwrap();
    assert!(
        Ledger::of_distro(data.path(), "machine-a", "abc-12")
            .unwrap()
            .consented()
    );
}

#[test]
fn a_distro_ledger_written_for_another_computer_grants_nothing_here() {
    let data = tempfile::tempdir().unwrap();
    let mut distro = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    distro.consent(true);
    distro.keep(data.path()).unwrap();
    let elsewhere = Ledger::of_distro(data.path(), "machine-b", "abc-12").unwrap();
    assert!(!elsewhere.consented());
}

#[test]
fn applying_to_a_distro_never_takes_the_document_while_this_computer_does() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/CLAUDE.md");

    let mut distro = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    distro.applied_to(at, ["dev_here-0001".to_string()]);
    assert!(!distro.took("dev_here-0001"));
    assert_eq!(distro.applied_at(at).collect::<Vec<_>>(), ["dev_here-0001"]);

    let mut mine = Ledger::open(data.path(), "machine-a");
    mine.applied_to(at, ["dev_here-0001".to_string()]);
    assert!(mine.took("dev_here-0001"));
}

#[test]
fn readers_are_empty_without_consent_and_only_the_yes_ones_count_with_it() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.let_read("kiro", true);
    assert!(ledger.readers().is_empty());
    assert_eq!(ledger.reader_said("kiro"), Some(true));

    ledger.consent(true);
    ledger.let_read("cline", false);
    assert_eq!(ledger.readers(), BTreeSet::from(["kiro".to_string()]));
    assert_eq!(ledger.reader_said("cline"), Some(false));
    assert_eq!(ledger.reader_said("antigravity"), None);

    ledger.let_read("kiro", false);
    assert!(ledger.readers().is_empty());
}

#[test]
fn a_ledger_from_before_the_readers_reads_with_them_closed() {
    let ledger: Ledger =
        serde_json::from_str(r#"{"machine":"machine-a","consented":true}"#).unwrap();
    assert!(ledger.readers().is_empty());
    assert_eq!(ledger.reader_said("kiro"), None);
    assert_eq!(ledger.kept_theirs(Path::new("/h/.kiro/skills/x")), None);
}

#[test]
fn what_the_person_said_for_a_reader_and_a_folder_is_read_back() {
    let data = tempfile::tempdir().unwrap();
    let folder = Path::new("/h/.kiro/skills/x");
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.let_read("kiro", true);
    ledger.keep_theirs(folder, true);
    ledger.keep(data.path()).unwrap();

    let again = Ledger::open(data.path(), "machine-a");
    assert_eq!(again.readers(), BTreeSet::from(["kiro".to_string()]));
    assert_eq!(again.kept_theirs(folder), Some(true));
    assert_eq!(again.kept_theirs(Path::new("/h/.kiro/skills/y")), None);

    let mut again = again;
    again.keep_theirs(folder, false);
    assert_eq!(again.kept_theirs(folder), Some(false));
}

#[cfg(windows)]
#[test]
fn a_kept_folder_is_the_same_whatever_its_case_or_slashes_on_windows() {
    let mut ledger = Ledger::fresh("machine-a");
    ledger.keep_theirs(Path::new(r"C:\Users\Rina\.kiro\skills\X"), true);
    assert_eq!(
        ledger.kept_theirs(Path::new("c:/users/rina/.kiro/skills/x")),
        Some(true)
    );
}

#[test]
fn a_ledger_reads_the_records_only_of_the_agents_it_was_told_to() {
    let mut ledger = Ledger::fresh("machine-a");
    assert!(!ledger.reads_records("claude-code"));

    ledger.read_records("claude-code", true);
    assert!(ledger.reads_records("claude-code"));
    assert!(!ledger.reads_records("gemini-cli"));

    ledger.read_records("claude-code", false);
    assert!(!ledger.reads_records("claude-code"));
}

#[test]
fn an_unnamed_ledger_reads_no_records() {
    let mut ledger = Ledger::fresh("");
    ledger.read_records("claude-code", true);

    assert!(!ledger.reads_records("claude-code"));
}

#[test]
fn the_records_an_agent_reads_survive_keeping_and_opening_on_the_same_computer_only() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.read_records("claude-code", true);
    ledger.keep(data.path()).unwrap();

    assert!(Ledger::open(data.path(), "machine-a").reads_records("claude-code"));
    assert!(!Ledger::open(data.path(), "machine-b").reads_records("claude-code"));
}

#[path = "ledger_rules_test.rs"]
mod rules_tests;

#[test]
fn a_distro_keeps_its_scripts_in_a_folder_of_its_own_and_this_computer_in_hooks() {
    let data = tempfile::tempdir().unwrap();
    let mine = Ledger::open(data.path(), "machine-a");
    assert_eq!(
        mine.scripts(data.path()),
        super::super::hooks_folder(data.path())
    );
    let distro = Ledger::of_distro(data.path(), "machine-a", "{ABC-12}").unwrap();
    assert_eq!(
        distro.scripts(data.path()),
        super::super::folder(data.path()).join("hooks.wsl.abc-12")
    );
    let other = Ledger::of_distro(data.path(), "machine-a", "ff-01").unwrap();
    assert_ne!(distro.scripts(data.path()), other.scripts(data.path()));
    assert_ne!(distro.scripts(data.path()), mine.scripts(data.path()));
}

#[test]
fn a_distro_key_is_lowercase_hex_without_braces_or_nothing() {
    assert_eq!(Ledger::distro_key("{ABC-12}").as_deref(), Some("abc-12"));
    assert_eq!(Ledger::distro_key("abc-12").as_deref(), Some("abc-12"));
    for bad in ["", "{}", "xyz", "../a", "ab c"] {
        assert_eq!(Ledger::distro_key(bad), None, "{bad:?}");
    }
}

fn reach() -> Reach {
    Reach {
        name: "Ubuntu-26.04".into(),
        home: "/home/mario".into(),
    }
}

#[test]
fn a_reach_says_where_the_distro_is_seen_from_windows_and_from_inside() {
    let reach = reach();
    assert_eq!(
        reach.root().to_string_lossy(),
        r"\\wsl.localhost\Ubuntu-26.04"
    );
    assert_eq!(
        reach
            .scratch()
            .to_string_lossy()
            .replace(char::from(92), "/"),
        "//wsl.localhost/Ubuntu-26.04/home/mario/.cache/tisty/hooks"
    );
    assert_eq!(reach.folder(), "/home/mario/.cache/tisty/hooks");
    let slashed = Reach {
        home: "/root/".into(),
        ..reach
    };
    assert_eq!(slashed.folder(), "/root/.cache/tisty/hooks");
    assert_eq!(
        slashed
            .scratch()
            .to_string_lossy()
            .replace(char::from(92), "/"),
        "//wsl.localhost/Ubuntu-26.04/root/.cache/tisty/hooks"
    );
}

#[test]
fn a_reach_is_kept_with_a_distro_ledger_and_a_ledger_without_one_still_loads() {
    let data = tempfile::tempdir().unwrap();
    let mut plain = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    assert_eq!(plain.reach(), None);
    plain.take_tisty_skills(true);
    plain.keep(data.path()).unwrap();
    let at = super::super::folder(data.path()).join("ledger.wsl.abc-12.json");
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(!text.contains("reach"), "{text}");
    let again = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    assert!(again.tisty_skills());
    assert_eq!(again.reach(), None);

    let mut reached = again;
    reached.reached_by(reach());
    reached.keep(data.path()).unwrap();
    assert!(std::fs::read_to_string(&at).unwrap().contains("reach"));
    let back = Ledger::of_distro(data.path(), "machine-a", "abc-12").unwrap();
    assert_eq!(back.reach(), Some(&reach()));
    assert!(back.tisty_skills());
}

fn brought() -> Brought {
    Brought {
        script: "/home/rina/.claude/hooks/guard.sh".into(),
        script_print: crate::attach::printed(b"exit 0\n"),
        from: vec![BroughtFrom {
            agent: "claude-code".into(),
            at: "/home/rina/.claude/settings.json".into(),
            event: "PreToolUse".into(),
            matcher: Some("^Bash$".into()),
            command: "bash ~/.claude/hooks/guard.sh".into(),
            timeout: Some(20),
            print: crate::attach::printed(b"{}"),
            taken: Some("{ \"command\": \"x\" }".into()),
        }],
    }
}

#[test]
fn where_a_hook_was_brought_from_is_read_back_and_forgotten_on_request() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.bring_from("hook-1", brought());
    ledger.keep(data.path()).unwrap();

    let mut again = Ledger::open(data.path(), "machine-a");
    assert_eq!(again, ledger);
    assert_eq!(again.brought("hook-1"), Some(&brought()));
    assert_eq!(again.all_brought().count(), 1);
    again.brought_mut("hook-1").unwrap().from[0].taken = None;
    assert_eq!(again.brought("hook-1").unwrap().from[0].taken, None);
    assert_eq!(
        again.forget_brought("hook-1").map(|one| one.script),
        Some(brought().script)
    );
    assert!(again.brought("hook-1").is_none());
}

#[test]
fn a_ledger_written_before_brought_hooks_existed_reads_without_error() {
    let data = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::fresh("machine-a");
    ledger.consent(true);
    ledger.keep(data.path()).unwrap();
    let at = super::super::folder(data.path()).join(ledger.file());
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(!text.contains("brought"), "an empty table is not written");
    let old: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(old.get("brought").is_none());
    let again = Ledger::open(data.path(), "machine-a");
    assert!(again.consented());
    assert_eq!(again.all_brought().count(), 0);

    // An entry kept without `taken` reads as not taken.
    let mut value = old;
    value["brought"] = serde_json::json!({"h": {"script": "s", "script_print": "p", "from": [
        {"agent": "codex", "at": "a", "event": "e", "matcher": null, "command": "c", "timeout": null, "print": "p"}]}});
    std::fs::write(&at, serde_json::to_vec(&value).unwrap()).unwrap();
    let read = Ledger::open(data.path(), "machine-a");
    assert_eq!(read.brought("h").unwrap().from[0].taken, None);
}
