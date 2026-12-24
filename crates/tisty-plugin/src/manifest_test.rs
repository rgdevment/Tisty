use super::*;
use serde_json::{Value, json};

fn with(head: &str, permissions: &str) -> Vec<u8> {
    format!(r#"{{{head}"permissions":[{permissions}],"contributes":{{}}}}"#).into_bytes()
}

macro_rules! identity {
    () => {
        r#""id":"kanban-board","name":"Kanban","version":"1.2.3","api":"1.0.0","#
    };
}

macro_rules! description {
    () => {
        r#""description":"A board.","#
    };
}

macro_rules! rest {
    () => {
        r#""author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"#
    };
}

const DESCRIPTION: &str = description!();
const IDENTITY: &str = identity!();
const REST: &str = rest!();
const HEAD: &str = concat!(identity!(), description!(), rest!());

fn perms(permissions: &str) -> Result<Manifest, Refusal> {
    read(&with(HEAD, permissions))
}

fn head(id: &str, name: &str, version: &str, api: &str) -> Vec<u8> {
    with(
        &format!(
            r#""id":"{id}","name":"{name}","version":"{version}","api":"{api}",{DESCRIPTION}{REST}"#
        ),
        "",
    )
}

fn unfitting(id: &str, field: &'static str) -> Refusal {
    Refusal::Unfitting {
        id: id.to_owned(),
        field,
    }
}

#[test]
fn a_valid_manifest_parses() {
    let manifest = read(
        br#"{"id":"kanban-board","name":"Kanban","version":"1.2.3","api":"1.0.5",
        "description":"A board.","author":{"name":"Ana","url":"https://example.com/ana"},
        "repository":"https://example.com/kanban","license":"Apache-2.0","tisty":">=1.0.0",
        "platforms":["linux","windows"],"contributes":{},"permissions":[
        {"id":"tasks.read","why":"To show your tasks.","required":true,"list":"Work"},
        {"id":"network.fetch","why":"It needs it.","required":false,"hosts":["b.com","a.com"]},
        {"id":"events.hear","why":"It needs it.","required":true,"event":"docs"}]}"#,
    )
    .unwrap();

    assert_eq!(manifest.id, "kanban-board");
    assert_eq!(manifest.version, Version::new(1, 2, 3));
    assert_eq!(manifest.api, Version::new(1, 0, 5));
    assert_eq!(manifest.description, "A board.");
    assert_eq!(manifest.author.name, "Ana");
    assert_eq!(manifest.author.url, "https://example.com/ana");
    assert_eq!(manifest.repository, "https://example.com/kanban");
    assert_eq!(manifest.license, "Apache-2.0");
    assert_eq!(manifest.tisty, VersionReq::parse(">=1.0.0").unwrap());
    assert_eq!(manifest.platforms, [Platform::Linux, Platform::Windows]);
    assert!(manifest.uses.is_empty());
    assert!(manifest.bundles.is_empty());
    assert_eq!(manifest.permissions.len(), 3);
    assert_eq!(manifest.permissions[0].why, "To show your tasks.");
    assert_eq!(
        manifest.permissions[0].reach,
        Reach::List("Work".to_owned())
    );
    assert_eq!(
        manifest.permissions[1].reach,
        Reach::Hosts(vec!["a.com".to_owned(), "b.com".to_owned()])
    );
    assert_eq!(
        manifest.permissions[2].reach,
        Reach::Event("docs".to_owned())
    );
}

#[test]
fn a_manifest_with_an_empty_list_of_permissions_parses() {
    let manifest = read(&head("abc", "Name", "0.1.0", "1.0.0")).unwrap();

    assert!(manifest.permissions.is_empty());
}

#[test]
fn a_field_tisty_does_not_know_is_unreadable() {
    for extra in [r#""styles":"x.css""#, r#""theme":{"styles":"x.css"}"#] {
        let bytes = format!(r#"{{{HEAD}{extra},"permissions":[],"contributes":{{}}}}"#);
        assert!(
            matches!(read(bytes.as_bytes()), Err(Refusal::Unreadable(_))),
            "{extra}"
        );
    }
}

#[test]
fn a_manifest_with_a_valid_theme_carries_it() {
    let bytes = format!(
        r##"{{{HEAD}"theme":{{"dark":{{"hover":"#ffffff0b"}}}},"permissions":[],"contributes":{{}}}}"##
    );

    let manifest = read(bytes.as_bytes()).unwrap();

    let theme = manifest.theme.unwrap();
    assert_eq!(theme.tokens(crate::theme::Mode::Dark).len(), 1);
}

#[test]
fn a_manifest_without_a_theme_has_none() {
    assert!(
        read(&head("abc", "Name", "1.0.0", "1.0.0"))
            .unwrap()
            .theme
            .is_none()
    );
}

#[test]
fn a_manifest_with_an_empty_theme_is_refused() {
    let bytes = format!(r#"{{{HEAD}"theme":{{}},"permissions":[],"contributes":{{}}}}"#);

    assert_eq!(read(bytes.as_bytes()), Err(Refusal::EmptyTheme));
}

#[test]
fn a_theme_that_fails_its_rules_refuses_the_manifest() {
    let bytes = format!(
        r##"{{{HEAD}"theme":{{"light":{{"brand":"#ffffff"}}}},"permissions":[],"contributes":{{}}}}"##
    );

    assert_eq!(
        read(bytes.as_bytes()),
        Err(Refusal::UnknownToken("brand".to_owned()))
    );
}

#[test]
fn a_field_a_permission_does_not_know_is_unreadable() {
    assert!(matches!(
        perms(r#"{"id":"store.own","why":"It needs it.","required":true,"extra":1}"#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn bytes_that_are_not_json_are_unreadable() {
    assert!(matches!(read(b"nope"), Err(Refusal::Unreadable(_))));
}

#[test]
fn a_permission_tisty_does_not_have_is_unknown() {
    assert_eq!(
        perms(r#"{"id":"tasks.delete","why":"It needs it.","required":true}"#),
        Err(Refusal::UnknownPermission("tasks.delete".to_owned()))
    );
}

#[test]
fn a_permission_that_says_its_class_is_unreadable() {
    assert!(matches!(
        perms(r#"{"id":"store.own","why":"It needs it.","required":true,"class":"minimal"}"#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn a_theme_without_contrast_is_refused_at_first_and_left_out_when_read_again() {
    let bytes = with(
        &format!(
            r##"{HEAD}"theme":{{"light":{{"bg":"#ffffff","panel":"#ffffff","rail":"#ffffff","desk":"#ffffff","sheet":"#ffffff","ink":"#ffffff","soft":"#57575c","faint":"#67676b","accent":"#0060e3"}}}},"##
        ),
        "",
    );

    assert!(matches!(read(&bytes), Err(Refusal::LowContrast { .. })));
    assert_eq!(read_again(&bytes).map(|one| one.theme), Ok(None));
}

#[test]
fn a_permission_without_required_is_unreadable() {
    assert!(matches!(
        perms(r#"{"id":"store.own"}"#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn locked_docs_cannot_be_required_but_can_be_optional() {
    assert_eq!(
        perms(r#"{"id":"docs.locked","why":"It needs it.","required":true}"#),
        Err(Refusal::MustBeOptional("docs.locked".to_owned()))
    );
    assert!(perms(r#"{"id":"docs.locked","why":"It needs it.","required":false}"#).is_ok());
}

#[test]
fn agents_sessions_cannot_be_required_but_can_be_optional() {
    assert_eq!(
        perms(r#"{"id":"agents.sessions","why":"It needs it.","required":true}"#),
        Err(Refusal::MustBeOptional("agents.sessions".to_owned()))
    );
    assert!(perms(r#"{"id":"agents.sessions","why":"It needs it.","required":false}"#).is_ok());
}

#[test]
fn an_id_that_is_not_lowercase_words_and_single_dashes_is_refused() {
    let long = "a".repeat(41);
    for id in [
        "ab",
        "Kanban",
        "9lives",
        "a--b",
        "abc-",
        long.as_str(),
        "a_b",
        "a b",
    ] {
        assert_eq!(
            read(&head(id, "Name", "1.0.0", "1.0.0")),
            Err(Refusal::BadId(id.to_owned())),
            "{id}"
        );
    }
}

#[test]
fn an_id_of_the_longest_size_is_accepted() {
    let longest = "a".repeat(40);

    assert!(read(&head(&longest, "Name", "1.0.0", "1.0.0")).is_ok());
    assert!(read(&head("a-1", "Name", "1.0.0", "1.0.0")).is_ok());
}

#[test]
fn a_name_that_is_empty_padded_or_has_control_characters_is_refused() {
    for name in [
        "",
        " x",
        "x ",
        "a\\u0007b",
        "   ",
        "Kanban\\u202enori",
        "Kan\\u200bban",
        "Kan\\u00adban",
        "Kan\\u3164ban",
        "Kan\\u2028ban",
        "\\ufeffKanban",
        "a\\u2066b",
    ] {
        assert!(
            matches!(
                read(&head("abc", name, "1.0.0", "1.0.0")),
                Err(Refusal::BadName(_))
            ),
            "{name:?}"
        );
    }
}

#[test]
fn a_name_over_sixty_characters_is_refused() {
    let name = "n".repeat(61);

    assert!(matches!(
        read(&head("abc", &name, "1.0.0", "1.0.0")),
        Err(Refusal::BadName(_))
    ));
}

#[test]
fn a_description_that_is_empty_or_too_long_is_refused() {
    for description in ["", &"d".repeat(301)] {
        let bytes = format!(
            r#"{{{IDENTITY}"description":"{description}",{REST}"permissions":[],"contributes":{{}}}}"#
        );
        assert_eq!(read(bytes.as_bytes()), Err(Refusal::BadDescription));
    }
}

#[test]
fn a_version_that_is_not_semver_is_refused() {
    for version in ["1.0", "v1.0.0", "x"] {
        assert_eq!(
            read(&head("abc", "Name", version, "1.0.0")),
            Err(Refusal::BadVersion(version.to_owned()))
        );
    }
}

#[test]
fn one_made_for_a_newer_api_is_ahead_whatever_else_it_carries() {
    for api in ["1.1.0", "2.0.0"] {
        for (at, more) in [
            ("/brandNew", json!({ "of": "tomorrow" })),
            ("/contributes/brandNew", json!([1])),
            ("/permissions", json!([{ "id": "brand.new", "until": 3 }])),
            ("/id", json!(7)),
        ] {
            let mut said = complete();
            said["api"] = json!(api);
            let (inside, key) = at.rsplit_once('/').unwrap();
            said.pointer_mut(inside).unwrap()[key] = more;

            assert!(
                matches!(read(said.to_string().as_bytes()), Err(Refusal::ApiAhead(_))),
                "{api} {at}"
            );
        }
    }
}

#[test]
fn one_broken_for_the_api_it_names_is_still_broken() {
    let mut said = complete();
    said["brandNew"] = json!(true);
    assert!(matches!(
        read(said.to_string().as_bytes()),
        Err(Refusal::Unreadable(_))
    ));

    for api in [json!("1.0"), json!(1), json!(null)] {
        said["api"] = api;
        assert!(matches!(
            read(said.to_string().as_bytes()),
            Err(Refusal::Unreadable(_))
        ));
    }
    assert!(matches!(
        read(br#"{"api":"9.0.0","#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn network_needs_hosts() {
    assert_eq!(
        perms(r#"{"id":"network.fetch","why":"It needs it.","required":true}"#),
        Err(unfitting("network.fetch", "hosts"))
    );
    assert_eq!(
        perms(r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":[]}"#),
        Err(unfitting("network.fetch", "hosts"))
    );
}

#[test]
fn a_host_that_is_not_a_plain_lowercase_name_is_refused() {
    for host in [
        "*.x.com",
        "x.com:443",
        "https://x.com",
        "X.com",
        "127.0.0.1",
        "localhost",
        "ipc.localhost",
        "tisty-plugin.localhost",
        "-a.com",
        "a-.com",
        "a..com",
    ] {
        let one = format!(
            r#"{{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["{host}"]}}"#
        );
        assert_eq!(
            perms(&one),
            Err(Refusal::BadHost(host.to_owned())),
            "{host}"
        );
    }
}

#[test]
fn a_repeated_host_is_refused() {
    assert_eq!(
        perms(
            r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["x.com","y.com","x.com"]}"#
        ),
        Err(Refusal::BadHost("x.com".to_owned()))
    );
}

#[test]
fn a_narrowing_the_permission_does_not_take_is_unfitting() {
    assert_eq!(
        perms(r#"{"id":"docs.read","why":"It needs it.","required":true,"list":"Work"}"#),
        Err(unfitting("docs.read", "list"))
    );
    assert_eq!(
        perms(r#"{"id":"tasks.read","why":"It needs it.","required":true,"folder":"Work"}"#),
        Err(unfitting("tasks.read", "folder"))
    );
    assert_eq!(
        perms(r#"{"id":"store.own","why":"It needs it.","required":true,"hosts":["x.com"]}"#),
        Err(unfitting("store.own", "hosts"))
    );
}

#[test]
fn a_list_or_folder_that_is_empty_is_unfitting() {
    assert_eq!(
        perms(r#"{"id":"tasks.read","why":"It needs it.","required":true,"list":""}"#),
        Err(unfitting("tasks.read", "list"))
    );
    assert_eq!(
        perms(r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":" x"}"#),
        Err(unfitting("docs.read", "folder"))
    );
}

#[test]
fn hearing_events_needs_a_known_event() {
    assert_eq!(
        perms(r#"{"id":"events.hear","why":"It needs it.","required":true}"#),
        Err(unfitting("events.hear", "event"))
    );
    assert_eq!(
        perms(r#"{"id":"events.hear","why":"It needs it.","required":true,"event":"mail"}"#),
        Err(unfitting("events.hear", "event"))
    );
    assert!(
        perms(r#"{"id":"events.hear","why":"It needs it.","required":true,"event":"sync"}"#)
            .is_ok()
    );
}

#[test]
fn the_same_permission_twice_is_refused() {
    assert_eq!(
        perms(
            r#"{"id":"store.own","why":"It needs it.","required":true},{"id":"store.own","why":"It needs it.","required":false}"#
        ),
        Err(Refusal::Repeated("store.own".to_owned()))
    );
    assert_eq!(
        perms(
            r#"{"id":"tasks.read","why":"It needs it.","required":true,"list":"A"},{"id":"tasks.read","why":"It needs it.","required":true,"list":"A"}"#
        ),
        Err(Refusal::Repeated("tasks.read".to_owned()))
    );
}

#[test]
fn the_same_permission_on_two_different_lists_is_fine() {
    let manifest = perms(
        r#"{"id":"tasks.read","why":"It needs it.","required":true,"list":"A"},{"id":"tasks.read","why":"It needs it.","required":true,"list":"B"}"#,
    )
    .unwrap();

    assert_eq!(manifest.permissions.len(), 2);
}

#[test]
fn network_twice_with_different_hosts_is_refused() {
    assert_eq!(
        perms(
            r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com"]},{"id":"network.fetch","why":"It needs it.","required":false,"hosts":["b.com"]}"#
        ),
        Err(Refusal::Repeated("network.fetch".to_owned()))
    );
}

fn reach_of(permission: &str) -> Reach {
    perms(permission).unwrap().permissions.remove(0).reach
}

#[test]
fn a_folder_named_diary_is_a_folder_like_any_other_to_both() {
    for id in ["docs.read", "docs.write"] {
        let said =
            format!(r#"{{"id":"{id}","why":"It needs it.","required":true,"folder":"diary"}}"#);
        assert_eq!(reach_of(&said), Reach::Folder("diary".to_owned()), "{id}");
    }
}

#[test]
fn the_diary_is_asked_for_writing_by_its_kind() {
    assert_eq!(
        reach_of(r#"{"id":"docs.write","why":"It needs it.","required":true,"kind":"diary"}"#),
        Reach::Diary
    );
}

#[test]
fn docs_write_takes_no_other_kind_and_the_diary_beside_nothing_else() {
    for narrowing in [
        r#""kind":"ideas""#,
        r#""kind":"acme-notes/journal""#,
        r#""kind":"Diary""#,
        r#""kind":"diary","folder":"notes""#,
        r#""kind":"diary","root":"agents""#,
        r#""kind":"diary","list":"Inbox""#,
    ] {
        let said =
            format!(r#"{{"id":"docs.write","why":"It needs it.","required":true,{narrowing}}}"#);
        assert_eq!(
            perms(&said),
            Err(unfitting("docs.write", "kind")),
            "{narrowing}"
        );
    }
}

fn private(kind: &str) -> String {
    format!(r#"{{"id":"docs.private","why":"It needs it.","required":true,"kind":{kind}}}"#)
}

#[test]
fn a_private_type_is_named_and_reads_as_said() {
    for kind in ["diary", "acme-notes/journal"] {
        assert_eq!(
            reach_of(&private(&format!("{kind:?}"))),
            Reach::Type(kind.to_owned())
        );
    }
}

#[test]
fn a_private_type_is_required_well_formed_and_only_for_docs_private() {
    let unfitting = |id: &str| {
        Err(Refusal::Unfitting {
            id: id.to_owned(),
            field: "kind",
        })
    };
    for kind in [
        "null",
        r#""""#,
        r#""Diary""#,
        r#""a b""#,
        r#""x/y""#,
        r#""acme/""#,
        r#""acme/a/b""#,
    ] {
        assert_eq!(perms(&private(kind)), unfitting("docs.private"), "{kind}");
    }
    assert_eq!(
        perms(r#"{"id":"docs.read","why":"It needs it.","required":true,"kind":"diary"}"#),
        unfitting("docs.read")
    );
}

#[test]
fn two_private_types_are_two_permissions() {
    let both = format!("{},{}", private(r#""diary""#), private(r#""acme/journal""#));
    assert_eq!(perms(&both).unwrap().permissions.len(), 2);
}

#[test]
fn the_root_agents_on_docs_read_and_docs_write_reads_as_the_agents_root_reach() {
    for id in ["docs.read", "docs.write"] {
        let said =
            format!(r#"{{"id":"{id}","why":"It needs it.","required":true,"root":"agents"}}"#);
        assert_eq!(reach_of(&said), Reach::Root(Root::Agents));
    }
}

#[test]
fn a_root_that_is_unknown_cased_or_empty_is_unfitting() {
    for root in ["desk", "Agents", "AGENTS", ""] {
        let said =
            format!(r#"{{"id":"docs.read","why":"It needs it.","required":true,"root":"{root}"}}"#);
        assert_eq!(perms(&said), Err(unfitting("docs.read", "root")));
    }
}

#[test]
fn a_root_beside_a_folder_is_unfitting() {
    assert_eq!(
        perms(
            r#"{"id":"docs.read","why":"It needs it.","required":true,"root":"agents","folder":"AGENTS"}"#
        ),
        Err(unfitting("docs.read", "root"))
    );
}

#[test]
fn a_root_on_a_permission_that_takes_no_folder_is_unfitting() {
    for id in ["tasks.read", "linked.read"] {
        let said =
            format!(r#"{{"id":"{id}","why":"It needs it.","required":true,"root":"agents"}}"#);
        assert_eq!(perms(&said), Err(unfitting(id, "root")));
    }
}

#[test]
fn any_other_folder_on_docs_read_stays_a_folder_reach() {
    assert_eq!(
        reach_of(r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":"Diary"}"#),
        Reach::Folder("Diary".to_owned())
    );
    assert_eq!(
        reach_of(r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":"work"}"#),
        Reach::Folder("work".to_owned())
    );
}

fn linked_manifest(permissions: &str, linked: &str) -> Result<Manifest, Refusal> {
    read(
        format!(r#"{{{HEAD}"permissions":[{permissions}],"contributes":{{}},"linked":{linked}}}"#)
            .as_bytes(),
    )
}

const LINKED_READ: &str = r#"{"id":"linked.read","why":"It needs it.","required":true}"#;

#[test]
fn a_linked_permission_without_linked_targets_is_refused() {
    assert_eq!(perms(LINKED_READ), Err(unfitting("linked.read", "linked")));
}

#[test]
fn a_linked_permission_with_an_empty_linked_list_is_refused() {
    assert_eq!(
        linked_manifest(LINKED_READ, "[]"),
        Err(unfitting("linked.read", "linked"))
    );
}

#[test]
fn the_first_linked_permission_is_the_one_named_when_linked_is_missing() {
    let both = r#"{"id":"linked.status","why":"It needs it.","required":true},{"id":"linked.write","why":"It needs it.","required":true}"#;

    assert_eq!(perms(both), Err(unfitting("linked.status", "linked")));
}

#[test]
fn linked_targets_without_a_linked_permission_are_refused() {
    assert_eq!(
        linked_manifest(
            r#"{"id":"tasks.read","why":"It needs it.","required":true}"#,
            r#"["{home}/.claude/skills/**"]"#
        ),
        Err(unfitting("linked", "linked"))
    );
}

#[test]
fn a_bad_linked_pattern_is_refused_naming_it() {
    assert_eq!(
        linked_manifest(LINKED_READ, r#"["{home}/.claude/**"]"#),
        Err(Refusal::BadTarget("{home}/.claude/**".to_owned()))
    );
}

#[test]
fn a_repeated_linked_pattern_is_refused() {
    assert_eq!(
        linked_manifest(
            LINKED_READ,
            r#"["{home}/.claude/skills/**","{home}/.Claude/skills/**"]"#
        ),
        Err(Refusal::BadTarget("{home}/.Claude/skills/**".to_owned()))
    );
}

#[test]
fn a_good_linked_list_is_read_into_the_manifest() {
    let manifest = linked_manifest(
        LINKED_READ,
        r#"["{home}/.claude/skills/**","{env:CODEX_HOME}/skills/**"]"#,
    )
    .unwrap();

    assert_eq!(
        manifest.linked,
        vec![
            "{home}/.claude/skills/**".to_owned(),
            "{env:CODEX_HOME}/skills/**".to_owned()
        ]
    );
}

#[test]
fn a_manifest_without_linked_has_no_targets() {
    assert!(perms("").unwrap().linked.is_empty());
}

fn complete() -> Value {
    let bytes = with(
        HEAD,
        r#"{"id":"store.own","why":"It needs it.","required":true}"#,
    );
    serde_json::from_slice(&bytes).unwrap()
}

fn without(at: &str) -> Result<Manifest, Refusal> {
    let mut manifest = complete();
    let (parent, key) = at.rsplit_once('/').unwrap_or(("", at));
    let parent = if parent.is_empty() {
        &mut manifest
    } else {
        manifest.pointer_mut(parent).unwrap()
    };
    parent.as_object_mut().unwrap().remove(key);
    read(manifest.to_string().as_bytes())
}

fn set(at: &str, value: Value) -> Result<Manifest, Refusal> {
    let mut manifest = complete();
    *manifest.pointer_mut(at).unwrap() = value;
    read(manifest.to_string().as_bytes())
}

fn missing(field: &str) -> Refusal {
    Refusal::MissingField(field.to_owned())
}

#[test]
fn a_complete_manifest_reads() {
    assert!(read(complete().to_string().as_bytes()).is_ok());
}

#[test]
fn each_required_field_missing_is_refused_naming_it() {
    for field in [
        "id",
        "name",
        "version",
        "api",
        "description",
        "author",
        "repository",
        "license",
        "tisty",
        "platforms",
        "permissions",
        "contributes",
    ] {
        assert_eq!(
            without(&format!("/{field}")),
            Err(missing(field)),
            "{field}"
        );
    }
}

#[test]
fn each_required_field_set_to_null_is_refused_naming_it() {
    for field in [
        "id",
        "name",
        "version",
        "api",
        "description",
        "author",
        "repository",
        "license",
        "tisty",
        "platforms",
        "permissions",
        "contributes",
    ] {
        assert_eq!(
            set(&format!("/{field}"), Value::Null),
            Err(missing(field)),
            "{field}"
        );
    }
}

#[test]
fn the_name_and_the_url_of_the_author_are_each_required() {
    for field in ["name", "url"] {
        let named = format!("author.{field}");
        assert_eq!(
            without(&format!("/author/{field}")),
            Err(missing(&named)),
            "{named}"
        );
        assert_eq!(
            set(&format!("/author/{field}"), Value::Null),
            Err(missing(&named)),
            "{named}"
        );
    }
}

#[test]
fn an_author_with_a_field_tisty_does_not_know_is_unreadable() {
    assert!(matches!(
        set(
            "/author",
            json!({"name": "Ana", "url": "https://example.com", "email": "a@b.c"})
        ),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn a_permission_without_its_why_is_refused_naming_the_permission() {
    assert_eq!(
        without("/permissions/0/why"),
        Err(missing("why (store.own)"))
    );
    assert_eq!(
        set("/permissions/0/why", Value::Null),
        Err(missing("why (store.own)"))
    );
}

#[test]
fn a_why_that_is_empty_padded_or_too_long_is_refused() {
    for why in ["", " ", " x", "x ", &"w".repeat(201), "a\u{7}b"] {
        assert_eq!(
            set("/permissions/0/why", json!(why)),
            Err(Refusal::BadField("why")),
            "{why:?}"
        );
    }
    assert!(set("/permissions/0/why", json!("w".repeat(200))).is_ok());
}

#[test]
fn an_author_name_that_is_empty_or_too_long_is_refused() {
    for name in ["", " ", "Ana ", &"n".repeat(61)] {
        assert_eq!(
            set("/author/name", json!(name)),
            Err(Refusal::BadField("author.name")),
            "{name:?}"
        );
    }
}

#[test]
fn an_address_that_is_not_a_plain_https_page_is_refused() {
    let cases = [
        "http://example.com",
        "ftp://example.com",
        "example.com",
        "//example.com",
        "https://",
        "https:///path",
        "https://user@example.com",
        "https://user:pass@example.com",
        "https://example.com:8080",
        "https://exa mple.com",
        "https://example.com/a b",
        "https://example.com/\"",
        "https://localhost",
        "https://127.0.0.1",
        "https://Example.com",
        "https://example",
        "https://-a.example.com",
        "https://a..example.com",
    ];
    for (at, field) in [("/author/url", "author.url"), ("/repository", "repository")] {
        for address in cases {
            assert_eq!(
                set(at, json!(address)),
                Err(Refusal::BadField(field)),
                "{at} {address}"
            );
        }
    }
}

#[test]
fn an_address_over_three_hundred_characters_is_refused() {
    let long = format!("https://example.com/{}", "a".repeat(300));

    assert_eq!(
        set("/repository", json!(long)),
        Err(Refusal::BadField("repository"))
    );
}

#[test]
fn an_address_with_a_path_a_query_and_a_fragment_is_accepted() {
    for address in [
        "https://example.com",
        "https://example.com/",
        "https://github.com/ana/kanban",
        "https://sub.example.com/a?b=c#d",
        "https://example.com?x=1",
    ] {
        assert!(set("/repository", json!(address)).is_ok(), "{address}");
        assert!(set("/author/url", json!(address)).is_ok(), "{address}");
    }
}

#[test]
fn a_tisty_range_that_is_not_one_is_refused() {
    for range in ["", "nope", ">=", "1.x.y", ">=1.0.0 <"] {
        assert_eq!(
            set("/tisty", json!(range)),
            Err(Refusal::BadField("tisty")),
            "{range:?}"
        );
    }
}

#[test]
fn a_first_tisty_over_sixty_characters_is_refused() {
    let longest = format!(">=1.0.0-{}", "a".repeat(52));
    assert_eq!(longest.len(), 60);
    assert!(set("/tisty", json!(longest)).is_ok());

    let over = format!("{longest}a");
    assert_eq!(set("/tisty", json!(over)), Err(Refusal::BadField("tisty")));
}

#[test]
fn the_first_tisty_is_kept_as_said() {
    for first in [">=1.0.0", ">=1.61", ">= 1.61.0", ">=1.61.0-rc.1"] {
        let manifest = set("/tisty", json!(first)).unwrap();

        assert_eq!(manifest.tisty, VersionReq::parse(first).unwrap(), "{first}");
    }
}

#[test]
fn a_tisty_with_an_end_said_or_implied_is_refused_with_its_why() {
    for range in [
        ">=1.0.0, <2.0.0",
        ">=1.0.0, >=1.1.0",
        "<2.0.0",
        ">1.0.0",
        "^1.2",
        "~1.2.3",
        "=1.2.3",
        "1.*",
        "1",
        "*",
    ] {
        assert_eq!(
            set("/tisty", json!(range)),
            Err(Refusal::TistyEnds(range.to_owned())),
            "{range}"
        );
    }
}

#[test]
fn platforms_that_are_empty_unknown_or_repeated_are_refused() {
    for platforms in [
        json!([]),
        json!(["bsd"]),
        json!(["Windows"]),
        json!([""]),
        json!(["windows", "windows"]),
        json!(["linux", "macos", "linux"]),
        json!("windows"),
    ] {
        let got = set("/platforms", platforms.clone());

        match platforms {
            Value::String(_) => assert!(matches!(got, Err(Refusal::Unreadable(_)))),
            _ => assert_eq!(got, Err(Refusal::BadField("platforms")), "{platforms}"),
        }
    }
}

#[test]
fn the_three_platforms_are_read_in_the_order_said() {
    let manifest = set("/platforms", json!(["macos", "linux", "windows"])).unwrap();

    assert_eq!(
        manifest.platforms,
        [Platform::Macos, Platform::Linux, Platform::Windows]
    );
}

#[test]
fn a_license_tisty_cannot_carry_is_refused() {
    assert_eq!(
        set("/license", json!("GPL-2.0-only")),
        Err(Refusal::BadLicense("GPL-2.0-only".to_owned()))
    );
    assert!(set("/license", json!("AGPL-3.0-only")).is_ok());
}

#[test]
fn a_manifest_with_linked_a_theme_and_documents_still_reads_them() {
    let mut all = complete();
    all["permissions"] = json!([
        {"id": "linked.read", "why": "It needs it.", "required": true}
    ]);
    all["linked"] = json!(["{home}/.claude/skills/**"]);
    all["theme"] = json!({"dark": {"hover": "#ffffff0b"}});
    all["documents"] = json!([{
        "kind": "kanban-board/minutes",
        "marker": {"field": "kind", "value": "kanban-board/minutes"},
        "madeBy": "person",
        "write": {"mode": "free", "signed": false, "rewrite": "yes", "attach": false},
    }]);

    let read = read(all.to_string().as_bytes()).unwrap();

    assert_eq!(read.linked, ["{home}/.claude/skills/**"]);
    assert!(read.theme.is_some());
    assert_eq!(read.documents.len(), 1);
}

#[test]
fn a_page_stays_awake_only_when_the_manifest_says_so() {
    let saying = |awake: Value| {
        let mut all = complete();
        all["awake"] = awake;
        read(all.to_string().as_bytes())
    };

    assert!(!perms("").unwrap().awake);
    assert!(!saying(json!(false)).unwrap().awake);
    assert!(saying(json!(true)).unwrap().awake);
    assert!(matches!(saying(json!("yes")), Err(Refusal::Unreadable(_))));
}

#[test]
fn a_plugin_that_shares_is_always_awake() {
    let mut all = complete();
    all["permissions"] = json!([
        {"id": "share.provider", "why": "It needs it.", "required": true}
    ]);
    assert!(read(all.to_string().as_bytes()).unwrap().awake);

    all["awake"] = json!(false);

    assert!(read(all.to_string().as_bytes()).unwrap().awake);
}

#[test]
fn only_an_https_page_is_told_as_where_a_plugin_is_kept() {
    let said =
        |at: &str| repository(format!(r#"{{"api":"9.0.0","repository":"{at}"}}"#).as_bytes());

    assert_eq!(
        said("https://example.com/kanban").as_deref(),
        Some("https://example.com/kanban")
    );
    for at in [
        "http://example.com",
        "file:///C:/a.exe",
        "https://a@b.com",
        "",
    ] {
        assert_eq!(said(at), None, "{at}");
    }
    assert_eq!(repository(b"{}"), None);
    assert_eq!(repository(b"not json"), None);
}
