use super::*;
use crate::manifest::Root;

fn grant(id: &str, required: bool, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required,
        reach,
        within: None,
    }
}

fn record(id: &str, api: &str, provenance: Provenance) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: api.to_owned(),
        print: "abc".to_owned(),
        provenance,
        sealed_by: None,
        declared: vec![
            grant("docs.read", false, Reach::Folder("A".to_owned())),
            grant(
                "network.fetch",
                false,
                Reach::Hosts(vec!["a.com".to_owned()]),
            ),
        ],
        granted: vec![grant("docs.read", false, Reach::Folder("A".to_owned()))],
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

#[test]
fn an_installed_record_round_trips_through_json() {
    let was = record("kanban-board", "1.0.0", Provenance::Listed);
    let text = serde_json::to_string(&was).unwrap();
    assert_eq!(serde_json::from_str::<Installed>(&text).unwrap(), was);
}

#[test]
fn a_served_api_is_ready() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert_eq!(one.standing(&[(1, 0)]), Standing::Ready);
}

#[test]
fn an_api_major_no_longer_served_is_disabled() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert_eq!(
        one.standing(&[(2, 0)]),
        Standing::Disabled(Refusal::ApiMajor(Version::new(1, 0, 0)))
    );
}

#[test]
fn an_api_ahead_of_tisty_is_disabled() {
    let one = record("kanban-board", "1.3.0", Provenance::Loose);
    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::ApiAhead(Version::new(1, 3, 0)))
    );
}

#[test]
fn an_unreadable_api_is_disabled() {
    let one = record("kanban-board", "garbage", Provenance::Loose);
    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::ApiUnreadable("garbage".to_owned()))
    );
}

#[test]
fn only_a_reserved_id_under_tistys_own_key_is_official() {
    assert!(!record("agents", "1.0.0", Provenance::Reviewed).is_official());
    assert!(record("tisty", "1.0.0", Provenance::ReviewedToChangeTisty).is_official());
    assert!(!record("agents", "1.0.0", Provenance::Listed).is_official());
    assert!(!record("agents", "1.0.0", Provenance::Loose).is_official());
    assert!(!record("kanban-board", "1.0.0", Provenance::ReviewedToChangeTisty).is_official());
}

#[test]
fn only_the_five_get_what_comes_with_being_carried_whatever_else_is_official() {
    let own = |id| record(id, "1.0.0", Provenance::ReviewedToChangeTisty);
    for id in crate::bundled::OFFICIALS {
        assert!(own(id).is_official() && own(id).came_with_tisty(), "{id}");
    }
    for id in ["tisty", "tisty-notes"] {
        assert!(own(id).is_official() && !own(id).came_with_tisty(), "{id}");
    }
    assert!(!record("agents", "1.0.0", Provenance::Reviewed).came_with_tisty());
}

#[test]
fn reach_serializes_in_lowercase_and_reads_back() {
    let list = Reach::List("Work".to_owned());
    assert_eq!(serde_json::to_string(&list).unwrap(), r#"{"list":"Work"}"#);
    assert_eq!(
        serde_json::from_str::<Reach>(r#"{"list":"Work"}"#).unwrap(),
        list
    );
    assert_eq!(
        serde_json::to_string(&Reach::Everything).unwrap(),
        r#""everything""#
    );
    assert_eq!(
        serde_json::from_str::<Reach>(r#""everything""#).unwrap(),
        Reach::Everything
    );
}

#[test]
fn a_grant_matches_by_id_and_reach_not_by_required() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert!(one.has_granted(&grant("docs.read", true, Reach::Folder("A".to_owned()))));
    assert!(!one.has_granted(&grant("docs.read", false, Reach::Everything)));
    assert!(one.has_declared(&grant(
        "network.fetch",
        true,
        Reach::Hosts(vec!["a.com".to_owned()])
    )));
    assert!(!one.has_granted(&grant(
        "network.fetch",
        false,
        Reach::Hosts(vec!["a.com".to_owned()])
    )));
}

fn guiding(id: &str, provenance: Provenance) -> Installed {
    let mut one = record(id, "1.0.0", provenance);
    one.granted
        .push(grant("mcp.guide", false, Reach::Everything));
    one.guides.insert("guide.md".to_owned(), "a".repeat(64));
    one
}

#[test]
fn an_official_plugin_with_a_granted_guide_offers_it() {
    assert!(!guiding("agents", Provenance::Reviewed).offers_guide(&[(1, 0)], false));
    assert!(guiding("agents", Provenance::ReviewedToChangeTisty).offers_guide(&[(1, 0)], false));
}

#[test]
fn a_community_plugin_offers_its_guide_only_when_the_switch_is_on() {
    let one = guiding("kanban-board", Provenance::Listed);
    assert!(!one.offers_guide(&[(1, 0)], false));
    assert!(one.offers_guide(&[(1, 0)], true));
}

#[test]
fn a_reserved_id_without_a_review_is_not_official_for_guides() {
    assert!(!guiding("agents", Provenance::Listed).offers_guide(&[(1, 0)], false));
}

#[test]
fn a_guide_is_not_offered_when_any_condition_is_missing() {
    let ready = guiding("agents", Provenance::ReviewedToChangeTisty);

    assert!(!ready.offers_guide(&[(2, 0)], true));

    let mut ungranted = ready.clone();
    ungranted.granted.retain(|one| one.id != "mcp.guide");
    assert!(!ungranted.offers_guide(&[(1, 0)], true));

    let mut unrecorded = ready.clone();
    unrecorded.guides.clear();
    assert!(!unrecorded.offers_guide(&[(1, 0)], true));

    let mut tongue_only = ready;
    tongue_only.guides.clear();
    tongue_only
        .guides
        .insert("guide.es.md".to_owned(), "a".repeat(64));
    assert!(!tongue_only.offers_guide(&[(1, 0)], true));
}

#[test]
fn a_record_written_without_guides_still_reads() {
    let mut value =
        serde_json::to_value(record("kanban-board", "1.0.0", Provenance::Loose)).unwrap();
    value.as_object_mut().unwrap().remove("guides");
    let read: Installed = serde_json::from_value(value).unwrap();
    assert!(read.guides.is_empty());
}

#[test]
fn the_reach_of_a_type_serializes_by_its_name_and_reads_back() {
    let diary = Reach::Type("diary".to_owned());
    assert_eq!(
        serde_json::to_string(&diary).unwrap(),
        r#"{"type":"diary"}"#
    );
    let one = grant("docs.private", true, diary);
    let back: Grant = serde_json::from_str(&serde_json::to_string(&one).unwrap()).unwrap();
    assert_eq!(back, one);
}

#[test]
fn the_agents_root_reach_is_written_as_a_root_and_reads_back() {
    let reach = Reach::Root(Root::Agents);
    assert_eq!(
        serde_json::to_string(&reach).unwrap(),
        r#"{"root":"agents"}"#
    );
    assert_eq!(
        serde_json::from_str::<Reach>(r#"{"root":"agents"}"#).unwrap(),
        reach
    );
    let one = grant("docs.write", true, reach);
    let back: Grant = serde_json::from_str(&serde_json::to_string(&one).unwrap()).unwrap();
    assert_eq!(back, one);
}

fn texts(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn approving_linked_patterns_adds_the_named_ones_once_and_sorted() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let named = texts(&["b/**", "a/**", "c/**"]);

    one.approve_linked(&named, &texts(&["c/**", "a/**"]))
        .unwrap();
    one.approve_linked(&named, &texts(&["a/**", "b/**", "b/**"]))
        .unwrap();

    assert_eq!(one.linked, texts(&["a/**", "b/**", "c/**"]));
}

#[test]
fn approving_a_linked_pattern_the_manifest_does_not_name_is_refused_and_changes_nothing() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let named = texts(&["a/**", "b/**"]);
    one.approve_linked(&named, &texts(&["a/**"])).unwrap();

    let refused = one.approve_linked(&named, &texts(&["b/**", "z/**"]));

    assert_eq!(refused, Err(Refusal::NotOffered("z/**".to_owned())));
    assert_eq!(one.linked, texts(&["a/**"]));
}

#[test]
fn a_record_saved_before_linked_existed_reads_with_none_approved() {
    let was = record("kanban-board", "1.0.0", Provenance::Listed);
    let mut value = serde_json::to_value(&was).unwrap();
    value.as_object_mut().unwrap().remove("linked");

    let read: Installed = serde_json::from_value(value).unwrap();

    assert!(read.linked.is_empty());
}

#[test]
fn a_record_with_no_linked_approved_is_saved_without_the_key() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Listed);
    assert!(!serde_json::to_string(&one).unwrap().contains("linked"));

    one.approve_linked(&texts(&["a/**"]), &texts(&["a/**"]))
        .unwrap();

    assert!(serde_json::to_string(&one).unwrap().contains("linked"));
}

#[test]
fn a_pattern_taken_back_is_gone_and_one_never_approved_is_refused() {
    let named = texts(&["a/**", "b/**"]);
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    one.approve_linked(&named, &named).unwrap();

    one.withdraw_linked("a/**").unwrap();
    assert_eq!(one.linked, texts(&["b/**"]));

    let refused = one.withdraw_linked("a/**");
    assert_eq!(refused, Err(Refusal::NotOffered("a/**".to_owned())));
    assert_eq!(one.linked, texts(&["b/**"]));
}

fn elsewhere() -> crate::runs::Platform {
    use crate::runs::Platform;
    [Platform::Windows, Platform::Macos, Platform::Linux]
        .into_iter()
        .find(|one| Some(*one) != crate::runs::Here::now().system)
        .unwrap()
}

fn for_another_system(provenance: Provenance) -> Installed {
    let mut one = guiding("agents", provenance);
    one.stated.platforms = vec![elsewhere()];
    one
}

#[test]
fn a_record_for_another_system_is_disabled_with_that_reason() {
    let one = for_another_system(Provenance::Reviewed);

    assert!(matches!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::OtherSystem(_))
    ));
}

#[test]
fn a_record_for_another_system_is_not_let_in_and_offers_no_guide() {
    let one = for_another_system(Provenance::Reviewed);

    assert!(!one.is_let_in(&[(1, 0)], true));
    assert!(!one.offers_guide(&[(1, 0)], true));
}

#[test]
fn a_record_for_this_system_is_ready() {
    let mut one = guiding("agents", Provenance::ReviewedToChangeTisty);
    one.stated.platforms = vec![elsewhere(), crate::runs::Here::now().system.unwrap()];

    assert_eq!(one.standing(&[(1, 0)]), Standing::Ready);
    assert!(one.offers_guide(&[(1, 0)], false));
}

#[test]
fn an_api_that_is_not_served_is_said_before_the_system() {
    let mut one = for_another_system(Provenance::Loose);
    one.api = "2.0.0".to_owned();

    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::ApiAhead(Version::new(2, 0, 0)))
    );
}

#[test]
fn without_what_it_needs_it_is_short_until_it_is_given_again() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Loose);
    let needed = grant("tasks.read", true, Reach::Everything);
    one.declared = vec![needed.clone()];
    one.granted = Vec::new();

    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Short(vec!["tasks.read".to_owned()])
    );
    assert!(!one.is_let_in(&[(1, 0)], true));
    assert_eq!(one.off(), [&needed], "the person can give it back");

    one.granted = vec![needed];
    assert_eq!(one.standing(&[(1, 0)]), Standing::Ready);
}

#[test]
fn one_waiting_to_be_served_is_neither_on_nor_to_be_turned_on() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let waits = grant("mcp.guard", false, Reach::Everything);
    one.declared.push(waits.clone());

    assert!(!one.off().contains(&&waits));
    assert_eq!(one.standing(crate::api::SERVED), Standing::Ready);
}

#[test]
fn a_grant_given_before_it_was_served_goes_and_is_asked_for_the_day_it_is() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let early = grant("sync.run", false, Reach::Everything);
    one.declared.push(early.clone());
    one.granted.push(early.clone());

    let on_the_day_it_waited = |grant: &Grant| grant.id != "sync.run";
    assert!(one.let_go(on_the_day_it_waited));

    assert!(!one.has_granted(&early));
    assert!(one.off().contains(&&early), "served now, and left off");
    assert!(!one.let_go(on_the_day_it_waited));
}

#[test]
fn one_that_needs_what_is_not_served_is_stopped_and_says_so() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let waits = grant("mcp.guard", true, Reach::Everything);
    one.declared.push(waits.clone());
    one.granted.push(waits.clone());

    let why = Standing::Disabled(Refusal::NotYet("mcp.guard".to_owned()));
    assert_eq!(one.standing(crate::api::SERVED), why);
    assert!(one.let_go_unserved());
    assert_eq!(one.standing(crate::api::SERVED), why);
}
