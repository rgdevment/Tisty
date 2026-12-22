use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::*;

const ALL: [Refused; 17] = [
    Refused::Unknown,
    Refused::Denied,
    Refused::Invalid,
    Refused::Busy,
    Refused::Cancelled,
    Refused::Unapproved,
    Refused::Missing,
    Refused::TooBig,
    Refused::Unfit,
    Refused::Changed,
    Refused::Full,
    Refused::Failed,
    Refused::Closed,
    Refused::Locked,
    Refused::Behind,
    Refused::Lacks(Lacks::system(Ask::Now)),
    Refused::Lacks(Lacks::nowhere("platform.wsl")),
];

fn document() -> Value {
    openrpc().unwrap()
}

fn method_of(document: &Value, name: &str) -> Value {
    document["methods"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == name)
        .cloned()
        .unwrap()
}

const FAKE_TEXT: Text = Text {
    summary: "Does it.",
    description: "",
    who: Who::Tisty,
    since: "1.0",
    result: "nothing",
    refusals: &[(Refused::Denied, "Not allowed.")],
    limits: &[],
};

macro_rules! fake {
    ($name:ident, $text:expr, $examples:expr) => {
        #[derive(Debug, Deserialize, JsonSchema)]
        #[allow(dead_code)]
        struct $name {
            #[schemars(description = "A thing.")]
            thing: String,
        }

        impl Call for $name {
            const NAME: &'static str = "docs.read";
            type Value = String;
        }

        impl Described for $name {
            const TEXT: Text = $text;

            fn examples() -> Vec<Example<String>> {
                $examples
            }
        }
    };
}

fn good_example() -> Vec<Example<String>> {
    vec![Example {
        name: "One",
        args: json!({ "thing": "x" }),
        value: "y".to_owned(),
    }]
}

fake!(
    NoSummary,
    Text {
        summary: " ",
        ..FAKE_TEXT
    },
    good_example()
);
fake!(NoExample, FAKE_TEXT, Vec::new());
fake!(
    BadExample,
    FAKE_TEXT,
    vec![Example {
        name: "Bad",
        args: json!({ "thing": 7 }),
        value: "y".to_owned(),
    }]
);
fake!(
    NoRefusalText,
    Text {
        refusals: &[(Refused::Denied, "")],
        ..FAKE_TEXT
    },
    good_example()
);
fake!(Fine, FAKE_TEXT, good_example());

#[test]
fn the_document_names_exactly_the_three_methods_and_each_is_known_to_the_bridge() {
    let document = document();
    let mut names: Vec<&str> = document["methods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["docs.read", "tasks.create", "ui.open"]);
    for name in names {
        let known =
            Method::named(name).is_some() || WINDOW_METHODS.iter().any(|(one, _)| *one == name);
        assert!(known, "{name}");
    }
}

#[test]
fn the_permission_and_risk_told_match_the_bridge_and_the_table() {
    let document = document();
    for method in document["methods"].as_array().unwrap() {
        let name = method["name"].as_str().unwrap();
        let id = match Method::named(name) {
            Some(known) => known.permission(),
            None => {
                WINDOW_METHODS
                    .iter()
                    .find(|(one, _)| *one == name)
                    .unwrap()
                    .1
            }
        };
        let rule = rule_of(id).unwrap();
        let told = &method["x-tisty-permissions"];
        let beside = Method::named(name).and_then(Method::beside);
        assert_eq!(told["needs"], if beside.is_some() { "any" } else { "all" });
        assert_eq!(told["of"][1]["id"].as_str(), beside);
        assert_eq!(told["of"][0]["id"], id);
        assert_eq!(told["of"][0]["risk"], rule.class.name());
    }
}

#[test]
fn every_published_number_of_a_refusal_is_distinct() {
    let numbers: BTreeSet<i32> = ALL.iter().map(|one| one.number()).collect();
    assert_eq!(numbers.len(), ALL.len());
}

#[test]
fn the_standard_refusals_keep_their_json_rpc_numbers() {
    assert_eq!(Refused::Unknown.number(), -32601);
    assert_eq!(Refused::Invalid.number(), -32602);
    assert_eq!(Refused::Failed.number(), -32603);
}

#[test]
fn a_permission_the_person_did_not_give_is_told_as_denied() {
    let lacks = Lacks {
        by: By::Person,
        permission: "tasks.read",
        ask: Ask::Settings,
    };
    let why = Refused::Lacks(lacks);
    assert_eq!(
        (why.word(), why.number()),
        ("denied", Refused::Denied.number())
    );
}

#[test]
fn the_errors_published_are_the_told_ones_with_their_numbers() {
    let document = document();
    let errors = document["components"]["errors"].as_object().unwrap();
    assert_eq!(errors.len(), Refused::TOLD.len() + 2);
    for (word, number) in [TIMEOUT, STOPPED] {
        assert_eq!(errors[word]["code"], number);
        assert_eq!(errors[word]["message"], word);
    }
    for word in document["x-tisty-errors"].as_object().unwrap().keys() {
        assert!(errors.contains_key(word), "{word}");
    }
    for why in Refused::TOLD {
        assert_eq!(errors[why.word()]["code"], why.number());
        assert_eq!(errors[why.word()]["message"], why.word());
    }
}

#[test]
fn every_param_has_a_description_and_the_required_ones_come_first() {
    let document = document();
    for method in document["methods"].as_array().unwrap() {
        let params = method["params"].as_array().unwrap();
        assert!(!params.is_empty());
        let mut optional_seen = false;
        for param in params {
            let said = param["description"].as_str().unwrap();
            assert!(!said.trim().is_empty());
            let required = param["required"].as_bool().unwrap();
            assert!(!(optional_seen && required), "{}", method["name"]);
            optional_seen |= !required;
        }
    }
}

#[test]
fn the_title_of_a_task_is_required_and_listed_first() {
    let task = method_of(&document(), "tasks.create");
    assert_eq!(task["params"][0]["name"], "title");
    assert_eq!(task["params"][0]["required"], true);
    assert_eq!(task["params"][1]["required"], false);
}

#[test]
fn no_param_of_ui_open_is_required_because_its_shapes_exclude_each_other() {
    let document = document();
    let open = method_of(&document, "ui.open");
    let params = open["params"].as_array().unwrap();
    assert_eq!(params.len(), 5);
    assert!(params.iter().all(|one| one["required"] == false));
    let reference = open["x-tisty-args"]["$ref"].as_str().unwrap();
    let name = reference.strip_prefix("#/components/schemas/").unwrap();
    assert!(document["components"]["schemas"].get(name).is_some());
}

#[test]
fn an_optional_argument_is_not_nullable_but_a_nullable_answer_field_is() {
    let document = document();
    let schemas = &document["components"]["schemas"];
    let list = &schemas["TasksCreateArgs"]["properties"]["list"];
    assert!(!list.to_string().contains("null"), "{list}");
    assert!(list.get("default").is_none());
    let title = &schemas["DocCard"]["properties"]["title"];
    assert!(title.to_string().contains("null"), "{title}");
}

#[test]
fn a_method_with_an_empty_text_is_an_error() {
    assert!(Made::new().method::<NoSummary>().is_err());
    assert!(Made::new().method::<NoRefusalText>().is_err());
}

#[test]
fn a_method_without_an_example_is_an_error() {
    let why = Made::new().method::<NoExample>().unwrap_err();
    assert!(why.contains("no example"), "{why}");
}

#[test]
fn a_method_whose_example_its_own_arguments_refuse_is_an_error() {
    let why = Made::new().method::<BadExample>().unwrap_err();
    assert!(why.contains("refuses its example"), "{why}");
}

#[test]
fn a_well_told_fake_method_is_accepted() {
    let mut made = Made::new();
    made.method::<Fine>().unwrap();
    assert_eq!(made.methods.len(), 1);
}

#[test]
fn the_limits_name_the_wait_and_the_concurrency_of_a_tisty_method_only() {
    let document = document();
    for name in ["docs.read", "tasks.create"] {
        let limits = &method_of(&document, name)["x-tisty-limits"];
        assert_eq!(limits["timeoutMs"], LONGEST_WAIT_MS);
        assert_eq!(limits["runningAtOnce"], MOST_RUNNING_EACH);
    }
    let window = &method_of(&document, "ui.open")["x-tisty-limits"];
    assert_eq!(window["timeoutMs"], LONGEST_WAIT_MS);
    assert!(window.get("runningAtOnce").is_none());
}

#[test]
fn what_is_locked_behind_barred_and_absent_keeps_the_number_the_contract_gave_it() {
    let numbers = [
        Refused::Locked,
        Refused::Behind,
        Refused::Lacks(Lacks::system(Ask::Now)),
        Refused::Lacks(Lacks::nowhere("platform.wsl")),
    ]
    .map(|one| (one.word(), one.number()));

    assert_eq!(
        numbers,
        [
            ("locked", 12),
            ("behind", 13),
            ("barred", 14),
            ("absent", 15)
        ]
    );
}
