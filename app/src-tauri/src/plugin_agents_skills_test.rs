use super::*;
use crate::answers::agents_sync::round_here;
use crate::plugin_agents::resolve::tests::link_folder;
use tisty_core::event::DocAdd;

const ABOUT: &str = "Reads PDF files.";
const SHARED: &str = ".agents/skills/x/SKILL.md";
const SHARED_SCRIPT: &str = ".agents/skills/x/scripts/a.py";
const CLAUDES: &str = ".claude/skills/x/SKILL.md";
const CLAUDES_SCRIPT: &str = ".claude/skills/x/scripts/a.py";

fn new_skill(name: &str, about: &str, to: &str) -> Value {
    json!({ "name": name, "about": about, "to": to })
}

fn moved(file: &str, to: &str) -> Value {
    json!({ "ids": [file], "to": to })
}

fn brought() -> Room {
    let mut room = room();
    room.bring(&[CLAUDE]);
    room
}

fn two_files(room: &mut Room) -> (String, String) {
    let one = doc_here(room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let two = doc_here(room, "codex", Kind::Skill, "x/scripts/a.py", "print(1)\n");
    (one, two)
}

fn written(room: &mut Room) {
    round_here(&mut room.session, &room.homes, HERE).unwrap();
}

fn shared_skill() -> (Room, String, String) {
    let mut room = brought();
    let (one, two) = two_files(&mut room);
    written(&mut room);
    (room, one, two)
}

fn shown(path: &str) -> String {
    path.split('/')
        .fold(PathBuf::from("~"), |at, step| at.join(step))
        .to_string_lossy()
        .into_owned()
}

fn told_lines(one: &Value) -> Vec<&str> {
    one["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|line| line["text"].as_str())
        .collect()
}

fn asked_files(asked: &Value) -> BTreeSet<PathBuf> {
    asked["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| plain(Path::new(one["at"].as_str().unwrap())))
        .collect()
}

impl Lab {
    fn making(&self, name: &str, about: &str, to: &str) -> Changes {
        self.foreseen(|session, homes, now| {
            let seed = agent_skills::seeded(session, name, about, to, None).unwrap();
            let root = agents_sync::root_of(&session.state).unwrap();
            let folder = global_folder(&session.state, root).unwrap_or(root);
            foreseeing::drafted(
                session,
                homes,
                now,
                &Drafts::over(session).made(&seed, folder),
            )
        })
    }

    fn moving_to(&self, file: &str, to: &str) -> Changes {
        self.foreseen(|session, homes, now| {
            let one = agent_skills::moving(session, file, to).unwrap().unwrap();
            let ops = agent_skills::rehomed(session, &one, to);
            let drafts = one
                .rewrites
                .iter()
                .fold(Drafts::over(session), |all, (doc, body)| {
                    all.rewritten(doc, body)
                })
                .told(ops);
            foreseeing::drafted(session, homes, now, &drafts)
        })
    }

    fn adds_a_file(&self, name: &str) {
        let body = agents::doc_of("codex", Kind::Skill, name, b"Added.\n").unwrap();
        let mut session = held(&self.lent.session);
        let root = agents_sync::root_of(&session.state).unwrap();
        let device = session.store.device().clone();
        let made = tisty_core::docs::create(&session.paths.docs(), &device, &body).unwrap();
        session
            .commit(Op::DocAdd {
                id: ulid::Ulid::generate(),
                d: DocAdd {
                    file: made.id,
                    folder: Some(root),
                    order: "c".to_string(),
                    said: Some(tisty_core::event::Said::of(&body).agreed()),
                    ..Default::default()
                },
            })
            .unwrap();
    }

    fn level(&self, file: &str) -> String {
        Card::of(&self.body(file)).unwrap().level
    }
}

#[test]
fn a_skill_is_made_with_the_yes_alone_showing_each_skill_file_it_writes() {
    let lab = lab("skill-made", brought());
    let foreseen = lab.making("pdf", ABOUT, GLOBAL);
    let mut both = [
        lab.at(".agents/skills/pdf/SKILL.md"),
        lab.at(".claude/skills/pdf/SKILL.md"),
    ];
    both.sort();
    assert_eq!(foreseen.keys().collect::<Vec<_>>(), [&both[0], &both[1]]);
    let before = lab.home();
    let docs_before = bodies(&held(&lab.lent.session)).len();

    let asked = lab
        .asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, GLOBAL))
        .unwrap();

    assert_eq!(lab.home(), before);
    assert_eq!(bodies(&held(&lab.lent.session)).len(), docs_before);
    assert_eq!(asked["does"], "starts", "{asked}");
    assert_eq!(asked["everywhere"], true);
    assert_eq!(asked["title"], "pdf");
    assert_eq!(asked["to"], Value::Null);
    assert_eq!(asked["loose"], json!([]));
    assert_eq!(asked["loses"], json!([]));
    assert_eq!(asked["rule"], Value::Null);
    for one in asked["files"].as_array().unwrap() {
        assert_eq!(one["does"], "makes", "{one}");
        let lines = told_lines(one);
        assert!(lines.contains(&"name: pdf"), "{lines:?}");
        assert!(
            lines.contains(&"description: Reads PDF files."),
            "{lines:?}"
        );
    }

    let made = lab.writes_as_foreseen(&asked, &foreseen).id.unwrap();

    assert_eq!(bodies(&held(&lab.lent.session)).len(), docs_before + 1);
    assert_eq!(lab.level(&made), GLOBAL);
}

#[test]
fn a_skill_for_claude_alone_names_claude_and_is_written_for_it_alone() {
    let lab = lab("skill-claude", brought());
    let foreseen = lab.making("pdf", ABOUT, "claude");
    assert_eq!(
        foreseen.keys().collect::<Vec<_>>(),
        [&lab.at(".claude/skills/pdf/SKILL.md")]
    );

    let asked = lab
        .asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, "claude"))
        .unwrap();

    assert_eq!(asked["to"], "Claude");
    assert_eq!(asked["everywhere"], true);
    lab.writes_as_foreseen(&asked, &foreseen);
}

#[test]
fn an_about_of_1000_plain_characters_is_taken() {
    let lab = lab("skill-long", brought());

    let asked = lab
        .asks(
            Method::AgentsCreateSkill,
            new_skill("pdf", &"a".repeat(1_000), GLOBAL),
        )
        .unwrap();

    assert_eq!(asked["does"], "starts");
}

#[test]
fn an_about_of_1000_accented_characters_is_taken() {
    let lab = lab("skill-accents", brought());

    let asked = lab.asks(
        Method::AgentsCreateSkill,
        new_skill("pdf", &"é".repeat(1_000), GLOBAL),
    );

    assert_eq!(asked.map(|one| one["does"].clone()), Ok(json!("starts")));
}

#[test]
fn a_skill_with_a_badly_shaped_name_about_or_level_is_invalid() {
    let lab = lab("skill-invalid", brought());
    let long = "a".repeat(1_001);
    for args in [
        new_skill("Pdf", ABOUT, GLOBAL),
        new_skill("my skill", ABOUT, GLOBAL),
        new_skill("pdf", "One.\nTwo.", GLOBAL),
        new_skill("pdf", "One.\rTwo.", GLOBAL),
        new_skill("pdf", &long, GLOBAL),
        new_skill("pdf", "   ", GLOBAL),
        new_skill("pdf", ABOUT, "nobody"),
    ] {
        assert_eq!(
            lab.asks(Method::AgentsCreateSkill, args.clone()),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn a_skill_is_unfit_under_tistys_names_or_one_taken_in_agents() {
    let mut room = brought();
    doc_here(
        &mut room,
        "claude",
        Kind::Skill,
        "taken/SKILL.md",
        "Body.\n",
    );
    let lab = lab("skill-names", room);
    let mut names = vec!["tisty".to_owned(), "tisty-x".to_owned(), "taken".to_owned()];
    names.extend(agents::shipped().into_iter().map(|one| one.skill));

    for name in names {
        assert_eq!(
            lab.asks(Method::AgentsCreateSkill, new_skill(&name, ABOUT, GLOBAL)),
            Err(Refused::Unfit),
            "{name}"
        );
    }
}

#[test]
fn a_skill_whose_about_holds_a_secret_is_unfit() {
    let lab = lab("skill-secret", brought());
    let token = ["ghp", "_", "1234567890abcdefghij", "klmnopqrstuvwx"].concat();
    for about in [
        token.clone(),
        format!("Calls the service with {token} inside."),
    ] {
        assert_eq!(
            lab.asks(Method::AgentsCreateSkill, new_skill("pdf", &about, GLOBAL)),
            Err(Refused::Unfit),
            "{}",
            about.replace(&token, "<token>")
        );
    }
}

#[test]
fn a_skill_is_unfit_over_a_different_skill_file_of_that_name_on_this_disk() {
    let room = brought();
    put(
        Path::new(&room.at(".claude/skills/pdf/SKILL.md")),
        "Mine.\n",
    );
    let lab = lab("skill-on-disk", room);
    let before = lab.all();

    assert_eq!(
        lab.asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, GLOBAL)),
        Err(Refused::Unfit)
    );
    assert_eq!(lab.all(), before);
}

#[test]
fn a_skill_is_not_made_for_an_assistant_turned_off_nor_without_reach_to_its_folder() {
    let off = lab("skill-off", brought());
    off.turn_off("claude");
    assert_eq!(
        off.asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, "claude")),
        Err(Refused::Closed)
    );

    let mut blind = lab("skill-blind", brought());
    blind.record.granted.retain(|one| one.id != DOCS);
    assert_eq!(
        blind.asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, GLOBAL)),
        Err(Refused::Denied)
    );
}

#[test]
fn a_shared_skill_moved_to_everyone_takes_every_file_and_keeps_the_old_copies() {
    let (room, one, two) = shared_skill();
    let lab = lab("move-global", room);
    let foreseen = lab.moving_to(&one, GLOBAL);
    let mut new = [lab.at(CLAUDES), lab.at(CLAUDES_SCRIPT)];
    new.sort();
    assert_eq!(foreseen.keys().collect::<Vec<_>>(), [&new[0], &new[1]]);

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, GLOBAL))
        .unwrap();

    assert_eq!(asked["does"], "moves", "{asked}");
    assert_eq!(asked["title"], "x");
    assert_eq!(asked["to"], Value::Null);
    assert_eq!(asked["everywhere"], true);
    assert_eq!(asked["loose"], json!([]));
    assert_eq!(asked["untouched"], json!([]));
    let answered = lab.writes_as_foreseen(&asked, &foreseen);
    assert_eq!(answered.id, None);
    assert_eq!(lab.level(&one), GLOBAL);
    assert_eq!(lab.level(&two), GLOBAL);
    assert!(lab.at(SHARED).is_file());
    assert!(lab.at(SHARED_SCRIPT).is_file());
}

#[test]
fn a_move_names_the_folders_left_behind_and_leaves_their_copies_on_disk() {
    let (room, one, two) = shared_skill();
    let lab = lab("move-loose", room);
    let foreseen = lab.moving_to(&two, "claude");
    let old = [SHARED, SHARED_SCRIPT].map(|name| std::fs::read(lab.at(name)).unwrap());

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&two, "claude"))
        .unwrap();

    assert_eq!(asked["to"], "Claude");
    assert_eq!(asked["everywhere"], true);
    assert_eq!(
        asked["loose"],
        json!([shown(".agents/skills/x")]),
        "{asked}"
    );
    lab.writes_as_foreseen(&asked, &foreseen);
    assert_eq!(lab.level(&one), "claude");
    assert_eq!(lab.level(&two), "claude");
    assert_eq!(
        [SHARED, SHARED_SCRIPT].map(|name| std::fs::read(lab.at(name)).unwrap()),
        old
    );
}

#[test]
fn a_move_of_a_skill_of_this_computer_alone_does_not_reach_the_others() {
    let mut room = brought();
    let file = agent_skills::skill_made(&mut room.session, "mine", ABOUT, "claude", true)
        .unwrap()
        .id;
    written(&mut room);
    let lab = lab("move-own", room);
    let foreseen = lab.moving_to(&file, GLOBAL);
    assert!(!foreseen.is_empty());

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&file, GLOBAL))
        .unwrap();

    assert_eq!(asked["does"], "moves");
    assert_eq!(asked["everywhere"], false, "{asked}");
    lab.writes_as_foreseen(&asked, &foreseen);
    assert_eq!(lab.level(&file), GLOBAL);
}

#[test]
fn a_move_to_the_level_a_skill_already_has_is_settled() {
    let (room, one, _) = shared_skill();
    let lab = lab("move-settled", room);

    assert_eq!(
        lab.asks(Method::AgentsMoveSkill, moved(&one, "codex")),
        Ok(json!({ "kind": "settled" }))
    );
}

#[test]
fn a_move_takes_exactly_one_document_in_a_list() {
    let (room, one, two) = shared_skill();
    let lab = lab("move-ids", room);

    for ids in [json!([]), json!([one, two]), json!(one), json!([1])] {
        assert_eq!(
            lab.asks(
                Method::AgentsMoveSkill,
                json!({ "ids": ids, "to": "claude" })
            ),
            Err(Refused::Invalid),
            "{ids}"
        );
    }
}

#[test]
fn a_rule_or_a_hook_is_not_moved_as_a_skill() {
    let hook = Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 20,
        agents: vec!["nobody".to_owned()],
    };
    let mut room = brought();
    let rule = global_rule(&mut room);
    let script = made(&mut room, "guard.md", "Words.\n");
    let body = hook_doc("guard.sh", None, &hook, "exit 2\n").unwrap();
    rewritten(&mut room.session, &script, &body).unwrap();
    let lab = lab("move-kinds", room);

    for file in [rule, script] {
        assert_eq!(
            lab.asks(Method::AgentsMoveSkill, moved(&file, "claude")),
            Err(Refused::Unfit),
            "{file}"
        );
    }
}

#[test]
fn a_skill_with_any_file_not_approved_is_not_moved() {
    let (room, one, two) = shared_skill();
    unapproved(&room, &two);
    let lab = lab("move-unapproved", room);

    assert_eq!(
        lab.asks(Method::AgentsMoveSkill, moved(&one, "claude")),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_skill_with_any_file_locked_is_not_moved() {
    let (mut room, one, two) = shared_skill();
    let id = doc_of_file(&room, &two);
    room.session.commit(Op::DocLock { id }).unwrap();
    let mut lab = lab("move-locked", room);
    lab.record
        .granted
        .push(grant("docs.locked", Reach::Everything));

    assert_eq!(
        lab.asks(Method::AgentsMoveSkill, moved(&one, "claude")),
        Err(Refused::Locked)
    );
}

#[test]
fn a_skill_is_not_moved_onto_a_name_the_target_level_has() {
    let (mut room, one, _) = shared_skill();
    doc_here(&mut room, "claude", Kind::Skill, "x/SKILL.md", "Other.\n");
    let lab = lab("move-taken", room);

    assert_eq!(
        lab.asks(Method::AgentsMoveSkill, moved(&one, "claude")),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_skill_with_a_file_out_of_reach_is_not_moved() {
    let (mut room, one, two) = shared_skill();
    hide_from_plugins(&mut room, &two);
    let lab = lab("move-hidden", room);

    assert_eq!(
        lab.asks(Method::AgentsMoveSkill, moved(&one, "claude")),
        Err(Refused::Denied)
    );
}

#[test]
fn a_file_of_the_persons_where_the_moved_skill_would_go_is_not_overwritten() {
    let (room, one, _) = shared_skill();
    put(Path::new(&room.at(CLAUDES)), "Mine.\n");
    let lab = lab("move-foreign", room);

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, GLOBAL))
        .unwrap();

    assert!(!asked_files(&asked).contains(&lab.at(CLAUDES)), "{asked}");
    assert_eq!(
        asked["untouched"],
        json!([{ "at": shown(CLAUDES), "why": "asks" }]),
        "{asked}"
    );
    lab.yes(&asked).unwrap();
    assert_eq!(std::fs::read(lab.at(CLAUDES)).unwrap(), b"Mine.\n");
}

#[test]
fn a_file_put_where_the_moved_skill_would_go_after_the_question_is_not_overwritten() {
    let (room, one, _) = shared_skill();
    let lab = lab("move-foreign-late", room);
    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, GLOBAL))
        .unwrap();
    put(&lab.at(CLAUDES), "Mine.\n");

    lab.refuses_the_yes(&asked, Refused::Changed);

    assert_eq!(std::fs::read(lab.at(CLAUDES)).unwrap(), b"Mine.\n");
}

#[test]
fn a_skill_edited_or_grown_between_the_question_and_the_yes_is_changed() {
    let (room, one, two) = shared_skill();
    let edited = lab("move-edited", room);
    let asked = edited
        .asks(Method::AgentsMoveSkill, moved(&one, "claude"))
        .unwrap();
    edited.pending_edit(&two, "print(1)", "print(2)");
    edited.refuses_the_yes(&asked, Refused::Changed);

    let (room, one, _) = shared_skill();
    let grown = lab("move-grown", room);
    let asked = grown
        .asks(Method::AgentsMoveSkill, moved(&one, "claude"))
        .unwrap();
    grown.adds_a_file("x/notes.md");
    grown.refuses_the_yes(&asked, Refused::Changed);
}

#[test]
fn a_skill_is_made_with_an_agent_paused_and_says_its_file_waits() {
    let lab = lab("skill-paused", brought());
    lab.turn_off("codex");

    let asked = lab
        .asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, GLOBAL))
        .unwrap();

    assert_eq!(
        asked["untouched"],
        json!([{ "at": shown(".agents/skills/pdf/SKILL.md"), "why": "paused" }]),
        "{asked}"
    );
    let foreseen = lab.making("pdf", ABOUT, GLOBAL);
    assert_eq!(
        foreseen.keys().collect::<Vec<_>>(),
        [&lab.at(".claude/skills/pdf/SKILL.md")]
    );
    lab.writes_as_foreseen(&asked, &foreseen);
}

#[test]
fn a_skill_is_made_over_a_linked_folder_without_writing_through_it() {
    let room = brought();
    let outside = tempfile::tempdir().unwrap();
    link_folder(&room.home.join(".claude").join("skills"), outside.path());
    let lab = lab("skill-linked", room);

    let asked = lab
        .asks(Method::AgentsCreateSkill, new_skill("pdf", ABOUT, "claude"))
        .unwrap();

    assert_eq!(asked["files"], json!([]));
    assert_eq!(
        asked["untouched"],
        json!([{ "at": shown(".claude/skills/pdf/SKILL.md"), "why": "shut" }]),
        "{asked}"
    );
    let made = lab.yes(&asked).unwrap();
    assert!(made.id.is_some());
    assert!(made.left.is_empty(), "{:?}", made.left);
    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn a_move_back_over_copies_the_person_took_away_says_so_and_does_not_make_them_again() {
    let (room, one, _) = shared_skill();
    let lab = lab("move-back", room);
    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, "claude"))
        .unwrap();
    lab.yes(&asked).unwrap();
    std::fs::remove_dir_all(lab.at(".agents/skills/x")).unwrap();

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, "codex"))
        .unwrap();

    assert_eq!(asked["files"], json!([]));
    assert_eq!(
        asked["untouched"],
        json!([
            { "at": shown(SHARED_SCRIPT), "why": "gone" },
            { "at": shown(SHARED), "why": "gone" }
        ]),
        "{asked}"
    );
    lab.yes(&asked).unwrap();
    assert_eq!(lab.level(&one), "codex");
    assert!(!lab.at(SHARED).exists());
}

#[test]
fn a_move_names_the_empty_files_of_a_skill_as_empty() {
    let mut room = brought();
    let one = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    doc_here(&mut room, "codex", Kind::Skill, "x/__init__.py", "");
    written(&mut room);
    let lab = lab("move-empty", room);

    let asked = lab
        .asks(Method::AgentsMoveSkill, moved(&one, "claude"))
        .unwrap();

    assert_eq!(
        asked["untouched"],
        json!([{ "at": shown(".claude/skills/x/__init__.py"), "why": "empty" }]),
        "{asked}"
    );
}
