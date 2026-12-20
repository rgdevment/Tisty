use super::*;

fn plugin(id: &str) -> Way {
    Way::Plugin(id.to_owned())
}

fn offering(id: &str) -> Ways {
    Ways::with([Offered {
        id: id.to_owned(),
        hosts: vec!["a.example.com".to_owned()],
    }])
}

fn chosen_in(home: &Path, way: Way) {
    let mut chosen = Chosen::default();
    chosen.choose(way);
    chosen.write(home).unwrap();
}

fn sent_by(id: &str) -> Sent {
    Sent {
        way: plugin(id),
        share: "s1".to_owned(),
        link: "https://a.example.com/s1".to_owned(),
    }
}

fn back(link: &str) -> HeldBy {
    HeldBy {
        plugin: "sender-plugin".to_owned(),
        share: "s1".to_owned(),
        link: link.to_owned(),
    }
}

fn code_of<T: std::fmt::Debug>(answer: Answer<T>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn sharing_goes_through_folio_when_nothing_was_ever_chosen() {
    let home = tempfile::tempdir().unwrap();
    assert!(through_folio(&Ways::folio_only(), home.path(), "a.md", false).is_ok());
}

#[test]
fn sharing_goes_through_folio_when_the_choice_file_is_unreadable() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("share-ways.json"), b"{ not json").unwrap();
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", false).is_ok());
}

#[test]
fn sharing_goes_through_folio_when_it_was_chosen() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), Way::Folio);
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", false).is_ok());
}

#[test]
fn a_chosen_plugin_that_is_offered_is_refused_here_as_elsewhere() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let answer = through_folio(&offering("sender-plugin"), home.path(), "a.md", false);
    assert_eq!(code_of(answer), ELSEWHERE);
}

#[test]
fn a_chosen_plugin_that_is_not_offered_is_refused_as_unavailable_and_never_falls_back_to_folio() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let answer = through_folio(&Ways::folio_only(), home.path(), "a.md", false);
    assert_eq!(code_of(answer), UNAVAILABLE);
}

#[test]
fn a_chosen_plugin_with_no_hosts_is_refused_as_unavailable() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let ways = Ways::with([Offered {
        id: "sender-plugin".to_owned(),
        hosts: Vec::new(),
    }]);
    assert_eq!(
        code_of(through_folio(&ways, home.path(), "a.md", false)),
        UNAVAILABLE
    );
}

#[test]
fn a_document_folio_already_holds_stays_with_folio_whatever_was_chosen() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    assert!(through_folio(&Ways::folio_only(), home.path(), "a.md", true).is_ok());
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", true).is_ok());
}

#[test]
fn a_way_set_for_one_document_does_not_touch_another() {
    let home = tempfile::tempdir().unwrap();
    let mut chosen = Chosen::default();
    chosen.sent("a.md", sent_by("sender-plugin"));
    chosen.write(home.path()).unwrap();
    let ways = offering("sender-plugin");
    assert_eq!(
        code_of(through_folio(&ways, home.path(), "a.md", false)),
        ELSEWHERE
    );
    assert!(through_folio(&ways, home.path(), "b.md", false).is_ok());
}

#[test]
fn a_plugin_called_folio_is_not_taken_for_folio() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("share-ways.json"),
        br#"{"usual":"plugin:folio"}"#,
    )
    .unwrap();
    let answer = through_folio(&Ways::folio_only(), home.path(), "a.md", false);
    assert_eq!(code_of(answer), UNAVAILABLE);
}

#[cfg(tisty_flag = "plugins")]
#[test]
fn only_the_open_plugins_approved_to_share_and_to_reach_a_host_are_offered_by_id() {
    use tisty_plugin::manifest::Reach;
    use tisty_plugin::record::{Grant, Installed};
    let grant = |id: &str, reach| Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    };
    let shares = || grant("share.provider", Reach::Everything);
    let reaches = || grant("network", Reach::Hosts(vec!["a.example.com".to_owned()]));
    let record = |id: &str, granted: Vec<Grant>| Installed {
        id: id.to_owned(),
        name: "Sender".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: tisty_plugin::trust::Provenance::Listed,
        declared: granted.clone(),
        granted,
        guides: std::collections::BTreeMap::new(),
        linked: Vec::new(),
    };
    let ways = offered_by(&[
        record("z-sender", vec![shares(), reaches()]),
        record("no-network", vec![shares()]),
        record("no-sharing", vec![reaches()]),
        record("a-sender", vec![shares(), reaches()]),
    ]);
    assert_eq!(
        ways.listed(),
        vec![Way::Folio, plugin("a-sender"), plugin("z-sender")]
    );
}

#[test]
fn words_leave_for_a_plugin_only_when_it_is_the_chosen_way_and_may_share_now() {
    let ways = offering("sender-plugin");
    let mut chosen = Chosen::default();
    assert_eq!(
        code_of(through_plugin(&ways, &chosen, "a.md", false)),
        UNAVAILABLE
    );
    chosen.choose(plugin("sender-plugin"));
    assert_eq!(
        through_plugin(&ways, &chosen, "a.md", false).unwrap().id,
        "sender-plugin"
    );
    assert_eq!(
        code_of(through_plugin(&ways, &chosen, "a.md", true)),
        UNAVAILABLE
    );
    assert_eq!(
        code_of(through_plugin(&Ways::folio_only(), &chosen, "a.md", false)),
        UNAVAILABLE
    );
}

#[test]
fn only_a_way_offered_now_is_chosen_and_folio_always_is() {
    let home = tempfile::tempdir().unwrap();
    let ways = offering("sender-plugin");
    let sender = Some("sender-plugin".to_owned());
    choose(&ways, home.path(), sender.clone()).unwrap();
    assert_eq!(Chosen::read(home.path()).usual(), plugin("sender-plugin"));

    let refused = choose(&ways, home.path(), Some("other-plugin".to_owned()));
    assert_eq!(code_of(refused), UNAVAILABLE);
    assert_eq!(Chosen::read(home.path()).usual(), plugin("sender-plugin"));

    choose(&Ways::folio_only(), home.path(), None).unwrap();
    assert_eq!(Chosen::read(home.path()).usual(), Way::Folio);
    assert_eq!(
        code_of(choose(&Ways::folio_only(), home.path(), sender)),
        UNAVAILABLE
    );
}

#[test]
fn the_window_is_told_the_plugins_offered_the_usual_one_and_who_holds_the_document() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("gone-plugin"));
    chosen.sent("a.md", sent_by("sender-plugin"));
    let ways = offering("sender-plugin");

    let told = standing(&ways, &chosen, "a.md", false);
    assert_eq!(told.plugins, ["sender-plugin"]);
    assert_eq!(told.usual.as_deref(), Some("gone-plugin"));
    assert_eq!(told.held, Some(back("https://a.example.com/s1")));

    assert_eq!(standing(&ways, &chosen, "b.md", false).held, None);
    let with_folio = standing(&ways, &chosen, "a.md", true);
    assert!(with_folio.with_folio);
    assert_eq!(with_folio.held, Some(back("https://a.example.com/s1")));
}

#[test]
fn a_share_that_came_back_is_kept_with_its_link_for_that_document_alone() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let ways = offering("sender-plugin");
    let link = came_back(
        &ways,
        home.path(),
        "a.md",
        false,
        back("https://a.example.com/s1"),
    );
    assert_eq!(link.unwrap(), "https://a.example.com/s1");
    let chosen = Chosen::read(home.path());
    assert_eq!(chosen.held("a.md"), Some(&sent_by("sender-plugin")));
    assert_eq!(chosen.held("b.md"), None);
}

#[test]
fn a_share_that_came_back_from_another_plugin_or_for_what_folio_holds_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let ways = offering("sender-plugin");
    let mut other = back("https://a.example.com/s1");
    other.plugin = "other-plugin".to_owned();
    assert_eq!(
        code_of(came_back(&ways, home.path(), "a.md", false, other)),
        UNAVAILABLE
    );
    let held = came_back(
        &ways,
        home.path(),
        "a.md",
        true,
        back("https://a.example.com/s1"),
    );
    assert_eq!(code_of(held), UNAVAILABLE);
    assert_eq!(Chosen::read(home.path()).held("a.md"), None);
}

#[test]
fn a_change_that_cannot_read_what_is_kept_writes_nothing() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("share-ways.json")).unwrap();
    let refused = choose(&Ways::folio_only(), home.path(), None);
    assert_eq!(code_of(refused), "shareWayUnwritten");
    assert!(home.path().join("share-ways.json").is_dir());
}

#[test]
fn a_link_is_kept_only_when_it_is_plain_https_on_an_approved_host() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let ways = offering("sender-plugin");
    let long = format!("https://a.example.com/{}", "a".repeat(LONGEST_LINK));
    for bad in [
        "",
        "a.example.com/s1",
        "http://a.example.com/s1",
        "https://b.example.com/s1",
        "https://a.example.com.evil.com/s1",
        "https://a.example.com@evil.com/s1",
        "https://me@a.example.com/s1",
        "https://a.example.com:8443/s1",
        "javascript:alert(1)",
        &long,
    ] {
        let answer = came_back(&ways, home.path(), "a.md", false, back(bad));
        assert_eq!(code_of(answer), GARBLED, "{bad:?}");
    }
    for share in ["", "a\nb", &"s".repeat(LONGEST_SHARE + 1)] {
        let mut one = back("https://a.example.com/s1");
        one.share = share.to_owned();
        let answer = came_back(&ways, home.path(), "a.md", false, one);
        assert_eq!(code_of(answer), GARBLED, "{share:?}");
    }
    assert_eq!(Chosen::read(home.path()).held("a.md"), None);
}

#[test]
fn a_text_goes_only_while_its_message_fits_the_bridge() {
    assert!(fits(&"a".repeat(LONGEST_TEXT - 2)));
    assert!(!fits(&"a".repeat(LONGEST_TEXT - 1)));
    assert!(!fits(&"\n".repeat(LONGEST_TEXT / 2)));
}
