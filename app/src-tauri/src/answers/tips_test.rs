use super::*;

fn through(client: Option<&str>) -> Facts {
    Facts {
        via: client.map(str::to_string),
        ..Facts::default()
    }
}

#[test]
fn a_skill_tip_names_the_agent_and_how_it_calls_a_skill() {
    let tip = said("skill-task", &through(Some("codex")));

    assert_eq!(
        tip,
        Tip {
            id: "skill-task",
            agent: Some("Codex".into()),
            calling: Calling::Dollar,
        }
    );
}

#[test]
fn each_skill_tip_follows_the_client_that_wrote_most() {
    for id in [
        "skill-task",
        "skill-define",
        "skill-idea",
        "skill-daily",
        "skill-bug",
        "skill-report",
    ] {
        let slash = said(id, &through(Some("claude-code")));
        let at = said(id, &through(Some("opencode")));

        assert_eq!(slash.calling, Calling::Slash, "{id}");
        assert_eq!(slash.agent.as_deref(), Some("Claude Code"), "{id}");
        assert_eq!(at.calling, Calling::At, "{id}");
        assert_eq!(at.agent.as_deref(), Some("OpenCode"), "{id}");
    }
}

#[test]
fn a_skill_tip_with_no_known_client_says_the_skill_in_words() {
    let tip = said("skill-define", &through(None));

    assert_eq!(tip.agent, None);
    assert_eq!(tip.calling, Calling::Said);
}

#[test]
fn a_client_without_its_own_way_is_named_and_said_in_words() {
    let tip = said("skill-daily", &through(Some("cursor")));

    assert_eq!(tip.agent.as_deref(), Some("Cursor"));
    assert_eq!(tip.calling, Calling::Said);
}

#[test]
fn a_tip_that_is_not_a_skill_never_names_an_agent() {
    for id in ["earlier", "quick-capture", "natural", "palette", "brainsty"] {
        let tip = said(id, &through(Some("codex")));

        assert_eq!(tip.id, id);
        assert_eq!(tip.agent, None, "{id}");
        assert_eq!(tip.calling, Calling::Said, "{id}");
    }
}

#[test]
fn the_tip_goes_to_the_window_with_camel_case_names_and_a_lowercase_calling() {
    let tip = said("skill-idea", &through(Some("opencode")));

    let json = serde_json::to_value(&tip).unwrap();

    assert_eq!(
        json,
        serde_json::json!({"id": "skill-idea", "agent": "OpenCode", "calling": "at"})
    );
}

mod sheets {
    use super::*;
    use tisty_core::event::{DeviceId, DocAdd, Event, Op, Said};

    struct Shelf {
        root: tempfile::TempDir,
        state: State,
        agent: DeviceId,
        person: DeviceId,
        clock: i64,
    }

    impl Shelf {
        fn new() -> Self {
            let mut state = State::default();
            let agent = DeviceId("dev_agent".into());
            state.agents.insert(agent.clone());
            Self {
                root: tempfile::tempdir().unwrap(),
                state,
                agent,
                person: DeviceId("dev_person".into()),
                clock: 1_000,
            }
        }

        fn put(&mut self, file: &str, by_agent: bool, brainstorm: bool, body: &str) -> ulid::Ulid {
            self.clock += 1;
            std::fs::write(self.root.path().join(format!("{file}.md")), body).unwrap();
            let id = ulid::Ulid::from_parts(u64::try_from(self.clock).unwrap(), 1);
            let by = if by_agent { &self.agent } else { &self.person };
            let d = DocAdd {
                file: file.into(),
                order: file.into(),
                said: Some(Said {
                    title: file.into(),
                    brainstorm,
                    ..Said::default()
                }),
                ..DocAdd::default()
            };
            let at = jiff::Timestamp::from_millisecond(self.clock).unwrap();
            self.state
                .apply(&Event::new(by.clone(), at, Op::DocAdd { id, d }));
            id
        }

        fn sheet(&mut self, file: &str, by_agent: bool) -> ulid::Ulid {
            self.put(
                file,
                by_agent,
                true,
                &tisty_core::brainstorm::opening("Ideas"),
            )
        }
    }

    #[test]
    fn only_top_level_brainstorm_docs_are_sheets_and_the_agent_flag_follows_the_writer() {
        let mut shelf = Shelf::new();
        shelf.sheet("hevp3wf9-0001", false);
        shelf.sheet("hevp3wf9-0002", true);
        shelf.put("hevp3wf9-0003", false, false, "# a plain paper\n");

        assert_eq!(
            sheets(&shelf.state),
            vec![
                ("hevp3wf9-0001".to_string(), false),
                ("hevp3wf9-0002".to_string(), true)
            ]
        );
    }

    #[test]
    fn sheets_come_in_the_order_of_their_ids_not_of_their_files() {
        let mut shelf = Shelf::new();
        let first = shelf.sheet("hevp3wf9-0009", false);
        let second = shelf.sheet("hevp3wf9-0001", true);

        let files: Vec<_> = sheets(&shelf.state)
            .into_iter()
            .map(|(file, _)| file)
            .collect();

        assert!(first < second);
        assert_eq!(files, vec!["hevp3wf9-0009", "hevp3wf9-0001"]);
    }

    #[test]
    fn an_archived_sheet_and_a_page_of_a_sheet_are_left_out() {
        let mut shelf = Shelf::new();
        let gone = shelf.sheet("hevp3wf9-0001", false);
        let kept = shelf.sheet("hevp3wf9-0002", false);
        shelf.clock += 1;
        let at = jiff::Timestamp::from_millisecond(shelf.clock).unwrap();
        shelf.state.apply(&Event::new(
            shelf.person.clone(),
            at,
            Op::DocArchive { id: gone },
        ));
        shelf.clock += 1;
        let page = ulid::Ulid::from_parts(u64::try_from(shelf.clock).unwrap(), 2);
        let d = DocAdd {
            file: "hevp3wf9-0003".into(),
            order: "hevp3wf9-0003".into(),
            page_of: Some(kept),
            said: Some(Said {
                title: "a page".into(),
                brainstorm: true,
                ..Said::default()
            }),
            ..DocAdd::default()
        };
        let at = jiff::Timestamp::from_millisecond(shelf.clock).unwrap();
        shelf.state.apply(&Event::new(
            shelf.person.clone(),
            at,
            Op::DocAdd { id: page, d },
        ));

        assert!(shelf.state.docs.contains_key(&page));
        assert_eq!(
            sheets(&shelf.state),
            vec![("hevp3wf9-0002".to_string(), false)]
        );
    }

    #[test]
    fn no_docs_means_no_sheets() {
        assert!(sheets(&State::default()).is_empty());
    }

    #[test]
    fn the_first_sheet_that_reads_as_a_brainstorm_is_the_one_read() {
        let mut shelf = Shelf::new();
        shelf.put("hevp3wf9-0001", true, true, "# no front matter\n");
        shelf.sheet("hevp3wf9-0002", true);
        shelf.sheet("hevp3wf9-0003", false);
        let found = sheets(&shelf.state);

        let (body, by_agent) = sheet_read(shelf.root.path(), &found).unwrap();

        assert!(tisty_markdown::front::brainstorm(&body));
        assert!(by_agent);
    }

    #[test]
    fn a_sheet_whose_file_is_missing_is_passed_over() {
        let mut shelf = Shelf::new();
        shelf.sheet("hevp3wf9-0001", true);
        shelf.sheet("hevp3wf9-0002", false);
        std::fs::remove_file(shelf.root.path().join("hevp3wf9-0001.md")).unwrap();
        let found = sheets(&shelf.state);

        let (_, by_agent) = sheet_read(shelf.root.path(), &found).unwrap();

        assert!(!by_agent);
    }

    #[test]
    fn nothing_is_read_when_no_sheet_reads_as_a_brainstorm() {
        let mut shelf = Shelf::new();
        shelf.put("hevp3wf9-0001", false, true, "# plain\n");
        let found = sheets(&shelf.state);

        assert_eq!(sheet_read(shelf.root.path(), &found), None);
        assert_eq!(sheet_read(shelf.root.path(), &[]), None);
    }

    #[test]
    fn the_ideas_of_the_sheet_read_are_the_ones_counted() {
        let mut shelf = Shelf::new();
        let at = jiff::civil::date(2026, 11, 11).at(9, 7, 0, 0);
        let mut body = tisty_core::brainstorm::opening("Ideas");
        for colour in ["blue", "pink", "green"] {
            body.push_str(&format!(
                "\n{}\n",
                tisty_core::brainstorm::jotted("an idea", at, colour)
            ));
        }
        shelf.put("hevp3wf9-0001", false, true, &body);
        let found = sheets(&shelf.state);

        let (read, _) = sheet_read(shelf.root.path(), &found).unwrap();

        assert_eq!(tisty_core::brainstorm::ideas(&read), 3);
    }
}
