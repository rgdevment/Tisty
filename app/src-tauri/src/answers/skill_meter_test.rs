use super::*;
use crate::answers::agents_sync::tests::room;

fn at(day: &str) -> jiff::Timestamp {
    format!("{day}T12:00:00Z").parse().unwrap()
}

fn skill_body(folder: &str, front: &str, words: &str) -> String {
    let file = format!("---\nname: {folder}\n{front}---\n{words}");
    agents::doc_of(
        "claude-code",
        Kind::Skill,
        &format!("{folder}/SKILL.md"),
        file.as_bytes(),
    )
    .unwrap()
}

fn installed_skill(folder: &str, readers: &[&str]) -> Installed {
    let body = skill_body(folder, "description: Fills forms\n", "Do it well.\n");
    let card = Card::of(&body).unwrap();
    installed_of(
        &card,
        &body,
        readers.iter().map(|one| (*one).to_string()).collect(),
    )
}

fn used(skill: &str, by: By, day: &str) -> SkillRun {
    SkillRun::of(at(day), "claude-code", skill, by).unwrap()
}

fn zone() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::UTC
}

#[test]
fn a_meter_serializes_in_camel_case() {
    let installed = vec![installed_skill("pdf-forms", &["cursor"])];
    let runs = vec![used("pdf-forms", By::Agent, "2026-12-07")];
    let json = serde_json::to_value(&measured(&installed, &runs, &zone())[0]).unwrap();
    for key in [
        "skill",
        "uses",
        "byAgent",
        "byPerson",
        "last",
        "usedDays",
        "unseenIn",
        "alwaysTokens",
        "onUseTokens",
    ] {
        assert!(json.get(key).is_some(), "{key}");
    }
    assert_eq!(json["skill"], "pdf-forms");
    assert_eq!(json["uses"], 1);
}

#[test]
fn a_skill_with_no_uses_gives_zeros_and_no_last_day() {
    let meter = &measured(&[installed_skill("pdf-forms", &[])], &[], &zone())[0];
    assert_eq!(meter.uses, 0);
    assert_eq!(meter.by_agent, 0);
    assert_eq!(meter.by_person, 0);
    assert_eq!(meter.used_days, 0);
    assert_eq!(meter.last, None);
    let json = serde_json::to_value(meter).unwrap();
    assert!(json["last"].is_null());
}

#[test]
fn a_slash_command_that_is_not_an_installed_skill_is_counted_nowhere() {
    let installed = vec![installed_skill("pdf-forms", &[])];
    let runs = vec![used("/deploy", By::Person, "2026-12-07")];
    let meters = measured(&installed, &runs, &zone());
    assert_eq!(meters.len(), 1);
    assert_eq!(meters[0].uses, 0);
}

#[test]
fn matching_ignores_case_and_a_leading_slash() {
    let installed = vec![installed_skill("pdf-forms", &[])];
    let runs = vec![
        used("PDF-Forms", By::Agent, "2026-12-07"),
        used("/pdf-forms", By::Person, "2026-12-07"),
    ];
    assert_eq!(measured(&installed, &runs, &zone())[0].uses, 2);
}

#[test]
fn a_skill_is_also_matched_by_the_name_in_its_front_matter() {
    let body = skill_body("pdf-forms", "description: Fills forms\n", "Do it.\n").replacen(
        "name: pdf-forms",
        "name: Form-Filler",
        1,
    );
    let card = Card::of(&body).unwrap();
    let one = installed_of(&card, &body, BTreeSet::new());
    assert_eq!(one.skill, "pdf-forms");
    assert!(one.called.contains("pdf-forms"));
    let runs = vec![used("form-filler", By::Agent, "2026-12-07")];
    assert_eq!(measured(&[one], &runs, &zone())[0].uses, 1);
}

#[test]
fn uses_split_by_who_asked_and_days_count_distinct_local_days() {
    let installed = vec![installed_skill("pdf-forms", &[])];
    let runs = vec![
        used("pdf-forms", By::Agent, "2026-12-05"),
        used("pdf-forms", By::Agent, "2026-12-05"),
        used("pdf-forms", By::Person, "2026-12-06"),
        used("pdf-forms", By::Person, "2026-12-07"),
        used("pdf-forms", By::Person, "2026-12-07"),
    ];
    let meter = &measured(&installed, &runs, &zone())[0];
    assert_eq!(meter.uses, 5);
    assert_eq!(meter.by_agent, 2);
    assert_eq!(meter.by_person, 3);
    assert_eq!(meter.used_days, 3);
    assert_eq!(meter.last, Some(at("2026-12-07")));
}

#[test]
fn each_skill_counts_only_its_own_uses() {
    let installed = vec![
        installed_skill("pdf-forms", &[]),
        installed_skill("review", &[]),
    ];
    let runs = vec![
        used("review", By::Agent, "2026-12-05"),
        used("review", By::Agent, "2026-12-06"),
        used("pdf-forms", By::Agent, "2026-12-06"),
    ];
    let meters = measured(&installed, &runs, &zone());
    assert_eq!(meters[0].uses, 1);
    assert_eq!(meters[1].uses, 2);
}

#[test]
fn the_context_cost_is_the_description_and_the_body_over_four_rounded_up() {
    let body = skill_body(
        "pdf-forms",
        "description: Fills in forms\n",
        "Open the form and fill every field.\n",
    );
    let card = Card::of(&body).unwrap();
    let one = installed_of(&card, &body, BTreeSet::new());
    assert_eq!(one.always_tokens, 4);
    assert_eq!(one.on_use_tokens, 9);
}

#[test]
fn a_skill_without_a_description_or_a_body_costs_nothing() {
    let body = skill_body("pdf-forms", "", "");
    let card = Card::of(&body).unwrap();
    let one = installed_of(&card, &body, BTreeSet::new());
    assert_eq!(one.always_tokens, 0);
    assert_eq!(one.on_use_tokens, 0);
}

#[test]
fn unseen_in_names_the_readers_whose_runs_tisty_cannot_see() {
    let installed = vec![installed_skill(
        "pdf-forms",
        &["claude-code", "claude", "codex", "cursor", "antigravity"],
    )];
    let meter = &measured(&installed, &[], &zone())[0];
    assert!(
        meter
            .unseen_in
            .contains(&super::super::agent_docs::named("cursor"))
    );
    assert!(
        meter
            .unseen_in
            .contains(&super::super::agent_docs::named("antigravity"))
    );
    assert!(
        !meter
            .unseen_in
            .contains(&super::super::agent_docs::named("claude"))
    );
    assert!(
        !meter
            .unseen_in
            .contains(&super::super::agent_docs::named("codex"))
    );
}

#[test]
fn uses_read_nothing_while_the_count_is_off_and_the_kept_lines_while_it_is_on() {
    let tmp = tempfile::tempdir().unwrap();
    let now = at("2026-12-08");
    assert!(skill_runs::kept(
        tmp.path(),
        &used("pdf-forms", By::Agent, "2026-12-07")
    ));
    assert!(uses(tmp.path(), now, false).is_empty());
    assert_eq!(uses(tmp.path(), now, true).len(), 1);
}

#[test]
fn uses_leave_out_lines_older_than_thirty_days() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(skill_runs::kept(
        tmp.path(),
        &used("pdf-forms", By::Agent, "2026-10-01")
    ));
    assert!(uses(tmp.path(), at("2026-12-08"), true).is_empty());
}

#[test]
fn turning_the_count_off_keeps_false_and_the_round_runs_after_seeing_it() {
    let room = room();
    let session = Mutex::new(room.session);
    let seen = std::cell::Cell::new(None);
    skill_use_kept(&session, false, |session| {
        seen.set(Some(held(session).config.skill_use()));
        Vec::new()
    })
    .unwrap();
    assert_eq!(seen.get(), Some(false));
    assert_eq!(held(&session).config.skill_use, Some(false));
}

#[test]
fn turning_the_count_on_clears_the_choice() {
    let room = room();
    let session = Mutex::new(room.session);
    skill_use_kept(&session, false, |_| Vec::new()).unwrap();
    let seen = std::cell::Cell::new(None);
    skill_use_kept(&session, true, |session| {
        seen.set(Some(held(session).config.skill_use()));
        Vec::new()
    })
    .unwrap();
    assert_eq!(seen.get(), Some(true));
    assert_eq!(held(&session).config.skill_use, None);
}
