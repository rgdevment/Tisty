use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

// The text an agent reads is a contract, so every wording change shows up in review.
fn ask(requests: &[Value]) -> Vec<Value> {
    let home = TempDir::new().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
        .arg("mcp")
        .env("TISTY_DATA", home.path().join("data"))
        .env("TISTY_CONFIG", home.path().join("config"))
        .env("TISTY_CACHE", home.path().join("cache"))
        .env("NO_COLOR", "1")
        .env("LANG", "en_US.UTF-8")
        .env_remove("LC_ALL")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut pipe = child.stdin.take().unwrap();
        for one in requests {
            writeln!(pipe, "{one}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect(line))
        .collect()
}

fn request(method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

fn rules(topic: Option<&str>) -> String {
    let mut arguments = serde_json::Map::from_iter([("kind".into(), json!("rules"))]);
    if let Some(one) = topic {
        arguments.insert("topic".into(), json!(one));
    }
    let said = ask(&[request(
        "tools/call",
        &json!({ "name": "workspace_guide", "arguments": arguments }),
    )]);
    said[0]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn the_instructions_an_agent_reads_when_it_connects() {
    let said = ask(&[request("server/discover", &json!({}))]);
    let text = said[0]["result"]["instructions"].as_str().unwrap();
    // The first line names today, which changes every day.
    let (_, kept) = text.split_once("\n\n").unwrap();
    insta::assert_snapshot!(kept);
}

const INSTRUCTIONS_AT_MOST: usize = 1_500;
const DOOR_AT_MOST: usize = 28_826;
const DOOR_SLACK: usize = 1_000;

#[test]
fn the_instructions_an_agent_reads_when_it_connects_stay_within_their_characters() {
    let said = ask(&[request("server/discover", &json!({}))]);
    let text = said[0]["result"]["instructions"].as_str().unwrap();
    let (_, kept) = text.split_once("\n\n").unwrap();
    let size = kept.chars().count();

    assert!(
        size <= INSTRUCTIONS_AT_MOST,
        "the instructions are {size} characters, past {INSTRUCTIONS_AT_MOST}"
    );
}

#[test]
fn what_an_agent_pays_to_have_tisty_connected_only_shrinks() {
    let said = ask(&[
        request("server/discover", &json!({})),
        request("tools/list", &json!({})),
    ]);
    let instructions = said[0]["result"]["instructions"].as_str().unwrap().len();
    let tools = serde_json::to_string(&said[1]["result"]["tools"])
        .unwrap()
        .len();
    let weight = instructions + tools;

    assert!(
        weight <= DOOR_AT_MOST,
        "connecting Tisty costs an agent {weight} bytes ({instructions} of instructions, {tools} of tools), past the {DOOR_AT_MOST} it may: say it in fewer words, or move the how-to into `rules`"
    );
    assert!(
        weight + DOOR_SLACK > DOOR_AT_MOST,
        "connecting Tisty now costs {weight} bytes: lower DOOR_AT_MOST to just above that, so the saving stays"
    );
}

#[test]
fn brain_read_and_sum_up_stay_within_the_weight_each_was_given() {
    let said = ask(&[request("tools/list", &json!({}))]);
    for (name, at_most) in [
        ("workspace_search", 2_600),
        ("workspace_read", 2_800),
        ("doc_annotate", 1_550),
    ] {
        let tool = said[0]["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap();
        let weight = serde_json::to_string(tool).unwrap().len();

        assert!(
            weight <= at_most,
            "`{name}` weighs {weight} bytes in the list, past the {at_most} it was given: say it in fewer words, or move the how-to into `workspace_guide`"
        );
    }
}

#[test]
fn the_general_rules_an_agent_is_handed() {
    insta::assert_snapshot!(rules(None));
}

#[test]
fn the_tidying_rules_an_agent_is_handed() {
    insta::assert_snapshot!(rules(Some("tidying")));
}

#[test]
fn the_idea_rules_an_agent_is_handed() {
    insta::assert_snapshot!(rules(Some("ideas")));
}

#[test]
fn the_task_rules_an_agent_is_handed() {
    insta::assert_snapshot!(rules(Some("tasks")));
}

#[test]
fn the_document_rules_an_agent_is_handed() {
    insta::assert_snapshot!(rules(Some("documents")));
}

const TAUGHT: [(&str, &str, &str); 8] = [
    ("idea", "tisty-idea", "# Tisty idea"),
    ("grill", "tisty-define", "# Tisty define"),
    ("kickoff", "tisty-task", "# Tisty task"),
    ("daily", "tisty-daily", "# Tisty daily"),
    ("handoff", "tisty-handoff", "# Tisty handoff"),
    ("compact", "tisty-consolidate", "# Tisty consolidate"),
    ("bug", "tisty-bug", "# Tisty bug"),
    ("report", "tisty-report", "# Tisty report"),
];

#[test]
fn each_recipe_topic_brings_its_recipe_alone() {
    for (topic, heading) in [
        ("plan", "## Plan"),
        ("catch-up", "## Catch up"),
        ("tidy", "## Tidy"),
    ] {
        let said = rules(Some(topic));
        assert!(said.starts_with(heading), "{topic}: {said}");
        assert_eq!(said.matches("\n## ").count(), 0, "{topic}: {said}");
    }
    for (topic, skill, heading) in TAUGHT {
        let said = rules(Some(topic));
        assert!(said.starts_with(&format!("{heading}\n")), "{topic}: {said}");
        assert_eq!(said, rules(Some(skill)), "{skill}");
        assert!(!said.starts_with("---"), "{topic}: {said}");
    }
}

#[test]
fn no_recipe_is_part_of_all_the_rules() {
    let all = rules(Some("all"));

    for heading in [
        "## Plan",
        "## Catch up",
        "## Tidy",
        "# Tisty idea",
        "# Tisty define",
        "# Tisty task",
        "# Tisty daily",
        "# Tisty handoff",
        "# Tisty consolidate",
        "# Tisty bug",
        "# Tisty report",
    ] {
        assert!(
            all.lines().all(|line| line != heading),
            "{heading} is part of all the rules"
        );
    }
}

#[test]
fn an_unknown_topic_says_so_and_brings_the_index() {
    let index = rules(None);
    let index = index.split_once("## What else to ask for").unwrap().1;
    for topic in ["tisty-plan", "nothing-like-it"] {
        let said = rules(Some(topic));

        assert!(
            said.starts_with(&format!("No topic is called {topic:?}.")),
            "{said}"
        );
        assert!(said.contains("## What else to ask for"), "{said}");
        assert!(said.contains(index), "{said}");
        assert!(said.contains("`topic: \"all\"`"), "{said}");
        assert!(
            !said.contains("## What Tisty is, and your place in it"),
            "an unknown topic does not hand the general rules over: {said}"
        );
    }
}

#[test]
fn no_topic_still_brings_the_general_rules_and_the_index() {
    assert_eq!(rules(Some("")), rules(None), "an empty topic reads as none");
    assert_eq!(
        rules(Some("  ")),
        rules(None),
        "a blank topic reads as none"
    );
    let said = rules(None);

    assert!(
        said.starts_with("## What Tisty is, and your place in it"),
        "{said}"
    );
    assert!(said.contains("## What else to ask for"), "{said}");
    assert!(!said.contains("No topic is called"), "{said}");
}

// What the index advertises in backticked quotes after `after`, up to the end of that bullet.
fn advertised(index: &str, after: &str) -> Vec<String> {
    let bullet = index.split_once(after).unwrap().1;
    let bullet = bullet.lines().next().unwrap();
    bullet
        .split('`')
        .filter_map(|piece| piece.strip_prefix('"')?.strip_suffix('"'))
        .map(str::to_string)
        .collect()
}

#[test]
fn every_skill_the_index_advertises_answers_its_recipe_by_name_and_by_short_name() {
    let index = rules(None);
    let index_only = index.split_once("## What else to ask for").unwrap().1;
    let names: Vec<String> = advertised(&index, "`topic` a skill's name:")
        .into_iter()
        .filter(|one| one.starts_with("tisty-"))
        .collect();
    let (_, aliases) = index.split_once("its short name answers too").unwrap();
    let aliases = advertised(&format!("x{aliases}"), "x");

    assert_eq!(names.len(), 8, "{names:?}");
    assert_eq!(aliases.len(), 8, "{aliases:?}");
    for (name, alias) in names.iter().zip(&aliases) {
        let by_name = rules(Some(name));
        let by_alias = rules(Some(alias));

        assert!(by_name.starts_with("# Tisty "), "{name}: {by_name}");
        assert!(!by_name.contains("No topic is called"), "{name}");
        assert!(!by_name.contains(index_only), "{name} answered the index");
        assert_eq!(by_name, by_alias, "{name} / {alias}");
    }
}

#[test]
fn every_recipe_the_topic_description_lists_answers_its_recipe() {
    let said = ask(&[request("tools/list", &json!({}))]);
    let guide = said[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "workspace_guide")
        .unwrap();
    let topic = guide["inputSchema"]["properties"]["topic"]["description"]
        .as_str()
        .unwrap();
    let (_, listed) = topic.split_once("recipes: ").unwrap();
    let listed: Vec<&str> = listed.split(';').next().unwrap().split('|').collect();

    assert_eq!(listed, ["plan", "catch-up", "handoff", "tidy"], "{topic}");
    assert!(topic.contains("skills: tisty-*"), "{topic}");
    for recipe in listed {
        let said = rules(Some(recipe));
        assert!(!said.contains("No topic is called"), "{recipe}: {said}");
        assert!(
            !said.contains("## What else to ask for"),
            "{recipe}: {said}"
        );
        assert!(!said.is_empty(), "{recipe}");
    }
}

#[test]
fn the_index_names_the_four_recipe_topics() {
    let said = rules(None);

    assert!(said.contains("`topic: \"plan\"`"), "{said}");
    assert!(said.contains("`\"catch-up\"`"), "{said}");
    assert!(said.contains("`\"handoff\"`"), "{said}");
    assert!(said.contains("`\"tidy\"`"), "{said}");
}

#[test]
fn the_index_names_the_skills_by_their_tisty_names_and_short_names() {
    for said in [rules(None), rules(Some("nothing-like-it"))] {
        for name in [
            "tisty-idea",
            "tisty-define",
            "tisty-task",
            "tisty-daily",
            "tisty-handoff",
            "tisty-consolidate",
            "tisty-bug",
            "tisty-report",
            "idea",
            "grill",
            "kickoff",
            "daily",
            "handoff",
            "compact",
            "bug",
            "report",
        ] {
            assert!(said.contains(&format!("`\"{name}\"`")), "{name}: {said}");
        }
    }
}

#[test]
fn each_newer_recipe_topic_brings_its_own_key_rule() {
    for (topic, rule) in [
        ("idea", "never past 140"),
        ("grill", "One question per message"),
        ("kickoff", "`parts`"),
        ("daily", "Read another harness's records"),
        ("compact", "`person_asked: true`"),
        ("bug", "no `priority`"),
        (
            "report",
            "| Hallazgo | Severidad | Evidencia | Qué se propone |",
        ),
    ] {
        let said = rules(Some(topic));
        assert!(said.contains(rule), "{topic}: {said}");
    }
}

#[test]
fn the_general_rules_name_the_link_for_the_person_and_say_where_each_address_belongs() {
    let said = rules(None);

    assert!(said.contains("`link_for_the_person`"), "{said}");
    assert!(said.contains("`tisty://` is for the person"), "{said}");
    assert!(
        said.contains("`tisty:doc/` is for links inside documents"),
        "{said}"
    );
}

#[test]
fn the_plan_recipe_says_to_name_by_title_linked() {
    let said = rules(Some("plan"));
    assert!(said.contains("by title, linked"), "{said}");
}

#[test]
fn the_handoff_keeps_the_brief_in_a_task_and_ends_with_a_line_to_paste() {
    let said = rules(Some("handoff"));

    assert!(said.contains("Write the handoff in a loose file"), "{said}");
    assert!(said.contains("brief in a task"), "{said}");
    assert!(said.contains("`task_create`"), "{said}");
    assert!(
        said.contains("last the line to paste in the other session"),
        "{said}"
    );
    for label in [
        "`Now:`",
        "`Next:`",
        "`Done:`",
        "`Left:`",
        "`Decided:`",
        "`Ruled out:`",
        "`Read:`",
    ] {
        assert!(said.contains(label), "{label}: {said}");
    }
    assert!(said.contains("never copies it"), "{said}");
    assert!(
        said.contains("Change the person's own headings or opening lines"),
        "{said}"
    );
    assert!(said.contains("whole over the last"), "{said}");
    assert!(said.contains("Retoma la tarea de Tisty"), "{said}");
}

#[test]
fn the_handoff_leaves_its_note_before_the_state() {
    let said = rules(Some("handoff"));

    let note = said.find("**Note what changes something.**").expect(&said);
    let state = said.find("**Write the state.**").expect(&said);
    assert!(note < state, "{said}");
    assert!(
        said.contains("so the state stays the newest word"),
        "{said}"
    );
    assert!(said.contains("«Bloqueado:»"), "{said}");
}

#[test]
fn catching_up_says_the_last_task_may_be_another_session_s() {
    let said = rules(Some("catch-up"));

    assert!(said.contains("may be another session's"), "{said}");
}

#[test]
fn the_instructions_name_the_plan_recipe() {
    let said = ask(&[request("server/discover", &json!({}))]);
    let text = said[0]["result"]["instructions"].as_str().unwrap();

    assert!(text.contains("recipes `plan`"), "{text}");
}

#[test]
fn the_guide_topic_names_the_plan_recipe() {
    let said = ask(&[request("tools/list", &json!({}))]);
    let guide = said[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "workspace_guide")
        .unwrap();
    let topic = guide["inputSchema"]["properties"]["topic"]["description"]
        .as_str()
        .unwrap();

    assert!(topic.contains("plan"), "{topic}");
}

#[test]
fn the_guide_says_a_skill_topic_is_logged_by_its_name_alone() {
    let said = ask(&[request("tools/list", &json!({}))]);
    let guide = said[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "workspace_guide")
        .unwrap();
    let described = guide["description"].as_str().unwrap();

    assert!(!described.contains("Read-only"), "{described}");
    assert!(
        described.contains("`tisty-*` topic logs its name only"),
        "{described}"
    );
}

#[test]
fn catching_up_only_reads() {
    let said = rules(Some("catch-up"));

    assert!(said.contains("It only reads"), "{said}");
    for reads in ["view: \"card\"", "`print`", "in_doc"] {
        assert!(said.contains(reads), "{reads}: {said}");
    }
    for writes in ["task_edit_steps", "task_note", "task_resolve", "doc_edit"] {
        assert!(!said.contains(writes), "{writes}: {said}");
    }
}

#[test]
fn the_guides_weigh_what_the_rules_tool_says_they_do() {
    for (topic, at_most) in [
        ("tasks", 13_869),
        ("documents", 12_600),
        ("tidying", 12_600),
        ("ideas", 12_600),
    ] {
        let size = rules(Some(topic)).chars().count();
        assert!(
            (3_000..=at_most).contains(&size),
            "«{topic}» is {size} characters, outside 3,000 to {at_most}"
        );
    }
    let all = rules(Some("all")).chars().count();
    assert!(all <= 38_758, "`all` is {all} characters, past 38,758");
}

#[test]
fn nothing_an_agent_is_handed_names_a_tool_that_moved() {
    let call = |name: &str, arguments: Value| {
        request(
            "tools/call",
            &json!({ "name": name, "arguments": arguments }),
        )
    };
    let prompts = ask(&[request("prompts/list", &json!({}))]);
    let mut asked = vec![
        request("server/discover", &json!({})),
        request("tools/list", &json!({})),
        request("prompts/list", &json!({})),
        call("workspace_guide", json!({ "kind": "rules" })),
        call("workspace_guide", json!({ "kind": "markdown" })),
        call(
            "workspace_guide",
            json!({ "kind": "markdown", "topic": "all" }),
        ),
        call("workspace_guide", json!({ "kind": "help", "lang": "en" })),
        call("workspace_guide", json!({ "kind": "help", "lang": "es" })),
    ];
    for topic in [
        "tasks",
        "documents",
        "tidying",
        "ideas",
        "plan",
        "catch-up",
        "handoff",
        "tidy",
        "all",
    ] {
        asked.push(call(
            "workspace_guide",
            json!({ "kind": "rules", "topic": topic }),
        ));
    }
    for prompt in prompts[0]["result"]["prompts"].as_array().unwrap() {
        asked.push(request(
            "prompts/get",
            &json!({ "name": prompt["name"], "arguments": {} }),
        ));
    }

    let answers = ask(&asked);

    assert_eq!(answers.len(), asked.len());
    for one in &answers {
        assert!(
            one.get("error").is_none() && one["result"]["isError"] != true,
            "every text is read, none refused: {one}"
        );
    }
    let said = serde_json::to_string(&answers).unwrap();
    for read in [
        "How Tisty itself works",
        "Pick up where I left off",
        "# Tisty Markdown",
    ] {
        assert!(said.contains(read), "{read} was not handed");
    }
    let moved = [
        "catch_up",
        "brain",
        "find",
        "outline_doc",
        "read_doc",
        "propose",
        "rename",
        "describe",
        "reschedule",
        "remind",
        "unplan",
        "reword_step",
        "reword_note",
        "say_done",
        "say_not_doing",
        "write_doc",
        "edit_doc",
        "append_doc",
        "restore_doc",
        "edit_table",
        "archive_doc",
        "flag_doc",
        "file_doc",
        "page_doc",
        "tongue_doc",
        "sum_up",
    ];
    let named: Vec<&str> = moved
        .into_iter()
        .filter(|name| said.contains(&format!("`{name}`")))
        .collect();
    assert!(
        named.is_empty(),
        "an agent is still pointed at {named:?}, which only answer that they moved"
    );
    let called: Vec<&str> = ["`plan` (", "`plan`(", "plan(", "call `plan`"]
        .into_iter()
        .filter(|form| said.contains(form))
        .collect();
    assert!(
        called.is_empty(),
        "an agent is still told to call the old plan tool: {called:?}"
    );
}

#[test]
fn the_names_of_the_tools_an_agent_is_offered() {
    let said = ask(&[request("tools/list", &json!({}))]);
    let names: Vec<&str> = said[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    insta::assert_json_snapshot!(names);
}

#[test]
fn every_tool_says_its_title_description_and_arguments() {
    let said = ask(&[request("tools/list", &json!({}))]);
    for tool in said[0]["result"]["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        insta::assert_json_snapshot!(name, tool);
    }
}

#[test]
fn the_plan_prompt_hands_over_the_plan_recipe() {
    let said = ask(&[request(
        "prompts/get",
        &json!({ "name": "plan_task", "arguments": { "work": "the export" } }),
    )]);
    let text = said[0]["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();

    assert!(text.starts_with("Plan «the export»"), "{text}");
    assert!(text.contains(&rules(Some("plan"))), "{text}");
}

const LEAD_ONLY: &str = "ticks, the state and saying it done are the lead's";

#[test]
fn the_plan_recipe_and_the_handoff_skill_say_the_state_and_ticks_are_the_leads() {
    for topic in ["plan", "tisty-handoff"] {
        let said = rules(Some(topic));
        assert!(said.contains(LEAD_ONLY), "{topic}: {said}");
    }
}
