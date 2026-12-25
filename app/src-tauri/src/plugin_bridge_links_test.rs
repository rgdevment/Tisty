use serde_json::{Value, json};
use tisty_core::api::links::links::{
    Around, Card, Decision as Read, DocFacts, Facts, Guessed as Alike, Near as Beside,
    Section as Part, TIES, TaskFacts, Tongue as Spoken, Used,
};
use tisty_core::model::Priority;
use tisty_plugin::calls::links::cards::Decision as Ruled;
use tisty_plugin::calls::tasks::Priority as Asked;

use super::*;

fn beside(id: &str) -> links::Near {
    Beside {
        id: id.to_owned(),
        kind: "task".to_owned(),
        title: format!("title of {id}"),
        state: Some("said_done".to_owned()),
    }
}

fn told(id: &str) -> Near {
    Near {
        id: id.to_owned(),
        kind: NodeKind::Task,
        title: format!("title of {id}"),
        state: Some(NodeState::SaidDone),
    }
}

fn around() -> Around {
    Around {
        book: Some(beside("book")),
        pages: vec![beside("page")],
        languages: vec![Spoken {
            lang: "es".to_owned(),
            doc: "spanish".to_owned(),
        }],
        part_of: Some(beside("whole")),
        parts: vec![beside("part")],
        origin: Some(beside("origin")),
        born: vec![beside("born")],
        ideas_from: Some(beside("source")),
        ideas: vec![beside("idea")],
        tags: vec!["home".to_owned()],
        files: vec![Used {
            file: "attachments/map.png".to_owned(),
            shows: Some("map".to_owned()),
        }],
        cites: vec![beside("cites")],
        mentions: vec![beside("mentions")],
        cited_by: vec![beside("cited")],
        mentioned_by: vec![beside("mentioned")],
    }
}

fn read_card(kind: &str, state: &str, facts: Facts) -> Card {
    Card {
        id: "one".to_owned(),
        kind: kind.to_owned(),
        title: "One".to_owned(),
        folder: None,
        list: None,
        state: state.to_owned(),
        standing: None,
        facts,
        around: Around::default(),
        guessed: Vec::new(),
        decisions: Vec::new(),
        decisions_more: None,
        sections: Vec::new(),
    }
}

fn full(kind: &str, facts: Facts) -> Card {
    Card {
        around: around(),
        guessed: vec![Alike {
            id: "alike".to_owned(),
            kind: "doc".to_owned(),
            title: "Alike".to_owned(),
            state: Some("archived".to_owned()),
            score: 0.42,
            shared: vec!["boat".to_owned(), "sail".to_owned()],
            method: "typo".to_owned(),
        }],
        decisions: vec![Read {
            line: 3,
            said: "Sail at dawn".to_owned(),
            replaced: true,
        }],
        decisions_more: Some(2),
        sections: vec![Part {
            title: "Route".to_owned(),
            level: 2,
            lines: [4, 9],
            bytes: [30, 120],
        }],
        ..read_card(kind, "open", facts)
    }
}

fn expected(kind: NodeKind) -> LinkCard {
    LinkCard {
        part_of: Some(told("whole")),
        parts: vec![told("part")],
        origin: Some(told("origin")),
        born: vec![told("born")],
        ideas_from: Some(told("source")),
        ideas: vec![told("idea")],
        page_of: Some(told("book")),
        pages: vec![told("page")],
        languages: vec![Tongue {
            language: "es".to_owned(),
            doc: "spanish".to_owned(),
        }],
        sections: vec![Section {
            title: "Route".to_owned(),
            level: 2,
            lines: Span { from: 4, to: 9 },
            bytes: Span { from: 30, to: 120 },
        }],
        decisions: vec![Ruled {
            line: 3,
            said: "Sail at dawn".to_owned(),
            replaced: true,
        }],
        decisions_more: 2,
        tags: vec!["home".to_owned()],
        files: vec![UsedFile {
            id: "attachments/map.png".to_owned(),
            shows: Some("map".to_owned()),
        }],
        cites: vec![told("cites")],
        mentions: vec![told("mentions")],
        cited_by: vec![told("cited")],
        mentioned_by: vec![told("mentioned")],
        guessed: vec![Guessed {
            id: "alike".to_owned(),
            kind: NodeKind::Doc,
            title: "Alike".to_owned(),
            state: Some(NodeState::Archived),
            score: 0.42,
            shared: vec!["boat".to_owned(), "sail".to_owned()],
            method: GuessedBy::Typo,
        }],
        ..LinkCard::bare("one".to_owned(), kind, "One".to_owned(), NodeState::Open)
    }
}

#[test]
fn a_card_of_a_document_loses_none_of_what_was_read() {
    let made: jiff::Timestamp = "2026-12-01T10:00:00Z".parse().unwrap();
    let wrote: jiff::Timestamp = "2026-12-02T11:00:00Z".parse().unwrap();
    let mut read = full(
        "doc",
        Facts::Doc(DocFacts {
            lang: Some("en".to_owned()),
            bytes: Some(900),
            lines: Some(40),
            words: Some(150),
            made: Some(made),
            wrote: Some(wrote),
        }),
    );
    read.folder = Some("Trips".to_owned());

    let got = card(read).unwrap();

    let want = LinkCard {
        place: Some("Trips".to_owned()),
        language: Some("en".to_owned()),
        bytes: Some(900),
        lines: Some(40),
        words: Some(150),
        created_at: Some("2026-12-01T10:00:00Z".to_owned()),
        changed_at: Some("2026-12-02T11:00:00Z".to_owned()),
        ..expected(NodeKind::Doc)
    };
    assert_eq!(got, want);
}

#[test]
fn a_card_of_a_task_loses_none_of_what_was_read() {
    let mut read = full(
        "task",
        Facts::Task(TaskFacts {
            priority: Some(Priority::Decide),
            date: Some(jiff::civil::date(2026, 12, 21)),
            deadline: Some(jiff::civil::date(2026, 12, 24)),
            steps: Some([1, 4]),
            steps_said: Some(2),
            source: Some("mail".to_owned()),
            links: vec!["https://example.test/a".to_owned()],
        }),
    );
    read.list = Some("Home".to_owned());
    read.standing = Some(Standing::DueSoon);

    let got = card(read).unwrap();

    let want = LinkCard {
        place: Some("Home".to_owned()),
        standing: Some(Due::DueSoon),
        priority: Some(Asked::Decide),
        day: Some("2026-12-21".to_owned()),
        deadline: Some("2026-12-24".to_owned()),
        steps: Some(StepsCount {
            done: 1,
            total: 4,
            said_done: 2,
        }),
        source: Some("mail".to_owned()),
        links: vec!["https://example.test/a".to_owned()],
        ..expected(NodeKind::Task)
    };
    assert_eq!(got, want);
    let said = serde_json::to_value(got).unwrap();
    assert_eq!(said["steps"], json!({"done": 1, "total": 4, "saidDone": 2}));
}

#[test]
fn a_card_with_nothing_beside_it_says_every_list_empty_and_the_rest_null() {
    let read = read_card("task", "open", Facts::Task(TaskFacts::default()));

    let got = serde_json::to_value(card(read).unwrap()).unwrap();

    for field in [
        "place", "standing", "priority", "day", "deadline", "steps", "partOf",
    ] {
        assert_eq!(got.get(field), Some(&Value::Null), "{field}");
    }
    for field in [
        "links", "parts", "tags", "files", "citedBy", "guessed", "sections",
    ] {
        assert_eq!(got.get(field), Some(&json!([])), "{field}");
    }
    assert_eq!(got["decisionsMore"], 0);
}

#[test]
fn every_state_of_the_core_is_told_in_kebab_case() {
    for (said, word) in [
        ("open", "open"),
        ("said_done", "said-done"),
        ("said_dropped", "said-dropped"),
        ("done", "done"),
        ("dropped", "dropped"),
        ("archived", "archived"),
    ] {
        let read = read_card("task", said, Facts::Task(TaskFacts::default()));
        let got = serde_json::to_value(card(read).unwrap()).unwrap();
        assert_eq!(got["state"], word, "{said}");
    }
}

#[test]
fn every_standing_of_the_core_is_told_in_kebab_case() {
    for (standing, word) in [
        (Standing::Undated, Value::Null),
        (Standing::Ahead, "ahead".into()),
        (Standing::Today, "today".into()),
        (Standing::Late, "late".into()),
        (Standing::Underway, "underway".into()),
        (Standing::DueSoon, "due-soon".into()),
        (Standing::Overdue, "overdue".into()),
    ] {
        let mut read = read_card("task", "open", Facts::Task(TaskFacts::default()));
        read.standing = Some(standing);
        let got = serde_json::to_value(card(read).unwrap()).unwrap();
        assert_eq!(got["standing"], word);
    }
}

#[test]
fn every_kind_of_the_core_is_told_by_its_word() {
    for word in ["doc", "page", "task", "tag", "file"] {
        let read = read_card(word, "open", Facts::Doc(DocFacts::default()));
        let got = serde_json::to_value(card(read).unwrap()).unwrap();
        assert_eq!(got["kind"], word);
    }
}

#[test]
fn every_way_of_guessing_is_told_by_its_word() {
    for method in ["words", "typo", "dictionary"] {
        let mut read = full("doc", Facts::Doc(DocFacts::default()));
        read.guessed[0].method = method.to_owned();
        let got = serde_json::to_value(card(read).unwrap()).unwrap();
        assert_eq!(got["guessed"][0]["method"], method);
    }
}

fn neuron(id: &str, kind: &str, state: Option<&str>) -> brainsty::Neuron {
    brainsty::Neuron {
        id: id.to_owned(),
        kind: kind.to_owned(),
        title: id.to_uppercase(),
        group: None,
        state: state.map(str::to_owned),
        when: None,
    }
}

fn drawn(nodes: Vec<brainsty::Neuron>) -> brainsty::Network {
    brainsty::Network {
        nodes,
        edges: Vec::new(),
        near: None,
        left_out: None,
        alike: Vec::new(),
    }
}

#[test]
fn a_network_loses_none_of_what_was_drawn() {
    let mut first = neuron("a", "doc", None);
    first.group = Some("trips".to_owned());
    first.when = Some("2026-12-21".to_owned());
    let read = brainsty::Network {
        near: Some(1),
        left_out: Some(brainsty::LeftOut { nodes: 7, edges: 9 }),
        alike: vec![(0, 1, 420, "boat sail".to_owned())],
        ..drawn(vec![first, neuron("b", "task", Some("said_dropped"))])
    };

    let got = serde_json::to_value(network(read).unwrap()).unwrap();

    assert_eq!(
        got,
        json!({
            "nodes": [
                {"id": "a", "kind": "doc", "title": "A", "group": "trips", "state": null,
                 "day": "2026-12-21"},
                {"id": "b", "kind": "task", "title": "B", "group": null,
                 "state": "said-dropped", "day": null},
            ],
            "edges": [],
            "near": 1,
            "leftOut": {"nodes": 7, "edges": 9},
            "guessed": [{"from": 0, "to": 1, "score": 0.42, "shared": ["boat", "sail"]}],
            "groups": [],
        })
    );
}

#[test]
fn a_score_in_thousandths_is_told_from_zero_to_one_and_no_words_are_an_empty_list() {
    let read = brainsty::Network {
        alike: vec![(0, 1, 0, String::new()), (1, 0, 1_000, "one".to_owned())],
        ..drawn(vec![neuron("a", "doc", None), neuron("b", "doc", None)])
    };

    let got = network(read).unwrap().guessed;

    assert_eq!((got[0].score, got[0].shared.len()), (0.0, 0));
    assert_eq!(
        (got[1].score, got[1].shared.clone()),
        (1.0, vec!["one".to_owned()])
    );
}

#[test]
fn an_edge_is_told_as_its_two_ends_and_the_place_of_its_tie() {
    let ties = u8::try_from(TIES.len()).unwrap();
    let read = brainsty::Network {
        edges: (0..ties).map(|tie| (0, 1, tie)).collect(),
        ..drawn(vec![neuron("a", "doc", None), neuron("b", "doc", None)])
    };

    let got = network(read).unwrap().edges;

    assert_eq!(TIES, ["cite", "mention", "structure", "tag", "uses"]);
    assert_eq!(
        got,
        (0..u32::from(ties))
            .map(|tie| [0, 1, tie])
            .collect::<Vec<_>>()
    );
}

#[test]
fn every_kind_and_state_of_a_node_is_told_by_its_word() {
    for kind in ["doc", "page", "task", "tag", "file"] {
        let got = network(drawn(vec![neuron("a", kind, None)])).unwrap();
        assert_eq!(serde_json::to_value(got).unwrap()["nodes"][0]["kind"], kind);
    }
    for (said, word) in [
        ("open", "open"),
        ("said_done", "said-done"),
        ("said_dropped", "said-dropped"),
        ("done", "done"),
        ("dropped", "dropped"),
        ("archived", "archived"),
    ] {
        let got = network(drawn(vec![neuron("a", "task", Some(said))])).unwrap();
        assert_eq!(
            serde_json::to_value(got).unwrap()["nodes"][0]["state"],
            word
        );
    }
}

#[test]
fn a_card_leaves_its_address_for_the_window_to_write() {
    let read = read_card("task", "open", Facts::Task(TaskFacts::default()));
    let told = serde_json::to_value(card(read).unwrap()).unwrap();
    assert_eq!(told.get("address"), Some(&Value::Null));
}
