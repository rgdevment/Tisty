use std::path::{Path, PathBuf};

use super::{brings_hooks, counts, enabled, tisty_content};
use crate::platform::{Current, Facts};

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn extension(root: &Path, folder: &str, name: &str, hooks: bool) -> PathBuf {
    let at = root.join("extensions").join(folder);
    put(
        &at.join("gemini-extension.json"),
        &format!("{{\"name\":\"{name}\",\"version\":\"1.0.0\"}}"),
    );
    if hooks {
        put(&at.join("hooks").join("hooks.json"), "{\"hooks\":{}}");
    }
    at
}

fn enablement(root: &Path, text: &str) {
    put(
        &root.join("extensions").join("extension-enablement.json"),
        text,
    );
}

fn settings(root: &Path, text: &str) {
    put(&root.join("settings.json"), text);
}

fn slashed(home: &Path) -> String {
    home.to_string_lossy().replace('\\', "/")
}

fn home_drive(home: &Path) -> Option<String> {
    let text = slashed(home);
    let text = text.trim_start_matches('/');
    let mut chars = text.chars();
    let letter = chars.next().filter(|it| it.is_ascii_alphabetic())?;
    (chars.next() == Some(':')).then(|| format!("{letter}:"))
}

fn gemini_rule(home: &Path) -> String {
    format!("!/{}/*", slashed(home).trim_matches('/'))
}

fn off_for(home: &Path) -> String {
    format!("{{\"tisty\":{{\"overrides\":[\"!{}/*\"]}}}}", slashed(home))
}

const OFF_EVERYWHERE: &str = "{\"tisty\":{\"overrides\":[\"!/*\"]}}";

fn rules(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

fn link_to(source: &Path) -> String {
    format!(
        "{{\"type\":\"link\",\"source\":{}}}",
        serde_json::to_string(&source.to_string_lossy()).unwrap()
    )
}

struct Room {
    tmp: tempfile::TempDir,
}

impl Room {
    fn new() -> Self {
        Room {
            tmp: tempfile::tempdir().unwrap(),
        }
    }

    fn home(&self) -> PathBuf {
        self.tmp.path().to_path_buf()
    }

    fn root(&self) -> PathBuf {
        self.tmp.path().join(".gemini")
    }

    fn brings(&self) -> Result<bool, PathBuf> {
        brings_hooks(&self.root(), &self.home())
    }
}

#[test]
fn nothing_is_brought_when_there_is_no_gemini_folder_or_no_extensions() {
    let room = Room::new();
    assert_eq!(room.brings(), Ok(false));

    std::fs::create_dir_all(room.root()).unwrap();
    assert_eq!(room.brings(), Ok(false));

    std::fs::create_dir_all(room.root().join("extensions")).unwrap();
    assert_eq!(room.brings(), Ok(false));
}

#[test]
fn the_extension_that_is_named_tisty_and_has_hooks_brings_them() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);

    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn it_is_the_name_in_the_manifest_that_counts_and_not_the_folders() {
    let room = Room::new();
    extension(&room.root(), "tisty", "something-else", true);
    assert_eq!(room.brings(), Ok(false));

    extension(&room.root(), "renamed-folder", "tisty", true);
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn an_extension_of_tisty_with_no_hooks_file_brings_none() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", false);
    assert_eq!(room.brings(), Ok(false));

    std::fs::create_dir_all(room.root().join("extensions/tisty/hooks/hooks.json")).unwrap();
    assert_eq!(room.brings(), Ok(false), "a folder is not a hooks file");
}

#[test]
fn files_beside_the_extension_folders_and_manifests_with_no_name_are_passed_over() {
    let room = Room::new();
    let extensions = room.root().join("extensions");
    put(&extensions.join("stray.txt"), "x");
    put(
        &extensions.join("nameless").join("gemini-extension.json"),
        "{}",
    );
    put(
        &extensions.join("numbered").join("gemini-extension.json"),
        "{\"name\":7}",
    );
    put(&extensions.join("empty").join("readme.md"), "x");
    assert_eq!(room.brings(), Ok(false));

    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn a_linked_extension_is_read_from_the_folder_it_points_to() {
    let room = Room::new();
    let source = room.home().join("checkouts").join("tisty-ext");
    put(
        &source.join("gemini-extension.json"),
        "{\"name\":\"tisty\"}",
    );
    put(&source.join("hooks").join("hooks.json"), "{}");
    let folder = room.root().join("extensions").join("tisty");
    put(
        &folder.join(".gemini-extension-install.json"),
        &link_to(&source),
    );

    assert_eq!(room.brings(), Ok(true));

    std::fs::remove_file(source.join("hooks").join("hooks.json")).unwrap();
    assert_eq!(room.brings(), Ok(false));
}

#[test]
fn a_link_to_a_folder_that_is_gone_brings_nothing_whatever_the_folder_itself_holds() {
    let room = Room::new();
    let gone = room.home().join("gone");
    let folder = extension(&room.root(), "tisty", "tisty", true);
    put(
        &folder.join(".gemini-extension-install.json"),
        &link_to(&gone),
    );

    assert_eq!(room.brings(), Ok(false));
}

#[test]
fn an_install_record_that_is_not_a_link_leaves_the_folder_as_the_content() {
    let room = Room::new();
    let folder = extension(&room.root(), "tisty", "tisty", true);
    let elsewhere = room.home().join("elsewhere");
    let source = serde_json::to_string(&elsewhere.to_string_lossy()).unwrap();

    for record in [
        format!("{{\"type\":\"git\",\"source\":{source}}}"),
        format!("{{\"type\":\"copy\",\"source\":{source}}}"),
        format!("{{\"source\":{source}}}"),
        "{\"type\":\"link\"}".to_string(),
        "{\"type\":\"link\",\"source\":5}".to_string(),
        "{}".to_string(),
    ] {
        put(&folder.join(".gemini-extension-install.json"), &record);
        assert_eq!(room.brings(), Ok(true), "{record}");
    }
}

#[test]
fn it_is_enabled_unless_the_enablement_file_turns_it_off_for_the_home_folder() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Ok(true), "no enablement file");

    enablement(&room.root(), "{}");
    assert_eq!(room.brings(), Ok(true), "no entry for tisty");

    enablement(&room.root(), &off_for(&room.home()));
    assert_eq!(
        room.brings(),
        Ok(false),
        "off for the home folder and below"
    );

    enablement(&room.root(), OFF_EVERYWHERE);
    assert_eq!(room.brings(), Ok(false), "turned off everywhere");

    enablement(&room.root(), "{\"tisty\":{\"overrides\":[]}}");
    assert_eq!(room.brings(), Ok(true));

    enablement(&room.root(), "{\"tisty\":{}}");
    assert_eq!(room.brings(), Ok(true), "no overrides");

    enablement(&room.root(), "{\"tisty\":{\"overrides\":\"!/*\"}}");
    assert_eq!(room.brings(), Ok(true), "overrides that are not a list");

    enablement(&room.root(), "{\"tisty\":{\"overrides\":[5,null,\"!/*\"]}}");
    assert_eq!(
        room.brings(),
        Ok(false),
        "rules that are not text are skipped"
    );
}

#[test]
fn only_the_entry_of_tisty_counts_in_the_enablement_file() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    enablement(
        &room.root(),
        &format!(
            "{{\"other\":{{\"overrides\":[\"!/*\"]}},\"tisty\":{{\"overrides\":[\"{}/*\"]}}}}",
            slashed(&room.home())
        ),
    );

    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn the_last_rule_that_applies_to_the_home_folder_wins() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    let home = slashed(&room.home());
    let said = |all: [&str; 2]| {
        let list: Vec<String> = all.iter().map(|one| format!("\"{one}\"")).collect();
        format!("{{\"tisty\":{{\"overrides\":[{}]}}}}", list.join(","))
    };

    enablement(
        &room.root(),
        &said([&format!("!{home}/*"), &format!("{home}/*")]),
    );
    assert_eq!(room.brings(), Ok(true), "turned off and then on again");

    enablement(
        &room.root(),
        &said([&format!("{home}/*"), &format!("!{home}/*")]),
    );
    assert_eq!(
        room.brings(),
        Ok(true),
        "a rule that turns it on somewhere counts"
    );

    enablement(&room.root(), &said(["/proj/*", "!/*"]));
    assert_eq!(room.brings(), Ok(true), "on for a path, off elsewhere");

    enablement(&room.root(), &said(["!/*", &format!("{home}/")]));
    assert_eq!(
        room.brings(),
        Ok(true),
        "off everywhere, on for exactly here"
    );
}

#[test]
fn a_rule_for_a_workspace_does_not_turn_it_off_for_the_home_folder() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    let workspace = room.home().join("projects").join("app");
    enablement(&room.root(), &off_for(&workspace));

    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn the_hooks_switch_of_geminis_settings_turns_the_extensions_hooks_off() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);

    settings(&room.root(), "{\"hooksConfig\":{\"enabled\":false}}");
    assert_eq!(room.brings(), Ok(false));

    for text in [
        "{\"hooksConfig\":{\"enabled\":true}}",
        "{\"hooksConfig\":{}}",
        "{\"hooksConfig\":{\"enabled\":\"false\"}}",
        "{\"hooksConfig\":{\"enabled\":null}}",
        "{\"hooksConfig\":false}",
        "{\"theme\":\"dark\"}",
        "[]",
        "null",
    ] {
        settings(&room.root(), text);
        assert_eq!(room.brings(), Ok(true), "{text}");
    }
}

#[test]
fn settings_that_turn_hooks_off_win_over_an_enabled_extension() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    enablement(&room.root(), "{\"tisty\":{\"overrides\":[\"/*\"]}}");
    settings(&room.root(), "{\"hooksConfig\":{\"enabled\":false}}");

    assert_eq!(room.brings(), Ok(false));
}

#[test]
fn a_manifest_that_is_not_json_is_skipped_and_the_other_folders_are_still_looked_at() {
    let room = Room::new();
    let folder = room.root().join("extensions").join("broken");
    put(&folder.join("gemini-extension.json"), "{ not read");
    assert_eq!(room.brings(), Ok(false));

    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn a_manifest_that_is_not_text_or_is_a_folder_is_skipped() {
    let room = Room::new();
    let folder = room.root().join("extensions").join("broken");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("gemini-extension.json"), b"Jos\xE9").unwrap();
    assert_eq!(room.brings(), Ok(false));

    std::fs::remove_file(folder.join("gemini-extension.json")).unwrap();
    std::fs::create_dir_all(folder.join("gemini-extension.json")).unwrap();
    assert_eq!(room.brings(), Ok(false));

    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn a_manifest_with_comments_or_a_mark_is_read() {
    let room = Room::new();
    let folder = room.root().join("extensions").join("tisty");
    put(
        &folder.join("gemini-extension.json"),
        "\u{feff}{ // mine\n \"name\": \"tisty\" /* x */ }",
    );
    put(&folder.join("hooks").join("hooks.json"), "{}");

    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn an_install_record_that_cannot_be_read_is_taken_for_no_link_and_the_folder_is_read_itself() {
    let room = Room::new();
    let folder = extension(&room.root(), "tisty", "tisty", true);
    let record = folder.join(".gemini-extension-install.json");

    put(&record, "{ not read");
    assert_eq!(room.brings(), Ok(true));

    std::fs::write(&record, b"Jos\xE9").unwrap();
    assert_eq!(room.brings(), Ok(true));

    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir_all(&record).unwrap();
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn an_install_record_that_cannot_be_read_never_hides_a_folder_with_no_manifest() {
    let room = Room::new();
    let folder = room.root().join("extensions").join("bare");
    put(&folder.join(".gemini-extension-install.json"), "{ not read");

    assert_eq!(room.brings(), Ok(false));
}

#[test]
fn enablement_and_settings_with_comments_are_read_normally() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    let home = slashed(&room.home());

    enablement(
        &room.root(),
        &format!(
            "\u{feff}{{ // mine\n \"tisty\": {{ /* off */ \"overrides\": [\"!{home}/*\"] }} }}"
        ),
    );
    assert_eq!(
        room.brings(),
        Ok(false),
        "off for home and below is honored"
    );

    enablement(
        &room.root(),
        "\u{feff}{ // mine\n \"tisty\": { /* off */ \"overrides\": [\"!/*\"] } }",
    );
    assert_eq!(room.brings(), Ok(false), "a commented rule is honored");

    enablement(
        &room.root(),
        &format!(
            "{{ \"tisty\": {{ \"overrides\": [ // off\n \"!{home}/*\", /* on again */ \"{home}/*\" ] }} }}"
        ),
    );
    assert_eq!(
        room.brings(),
        Ok(true),
        "comments between rules keep the order"
    );

    enablement(&room.root(), "{}");
    settings(
        &room.root(),
        "{ // hooks\n \"hooksConfig\": { /* no */ \"enabled\": false } }",
    );
    assert_eq!(
        room.brings(),
        Ok(false),
        "commented settings turn hooks off"
    );

    settings(
        &room.root(),
        "\u{feff}{ // hooks\n \"hooksConfig\": { \"enabled\": true } }",
    );
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn json_that_is_still_broken_after_comments_are_stripped_is_an_error() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    let at = room.root().join("settings.json");

    settings(&room.root(), "{ // only a comment\n \"hooksConfig\": ");
    assert_eq!(room.brings(), Err(at));
}

#[test]
fn an_enablement_file_that_cannot_be_read_names_itself_once_the_extension_has_hooks() {
    let room = Room::new();
    let at = room
        .root()
        .join("extensions")
        .join("extension-enablement.json");
    enablement(&room.root(), "{ not read");
    extension(&room.root(), "tisty", "tisty", false);
    assert_eq!(room.brings(), Ok(false), "nothing to ask it about");

    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Err(at.clone()));

    std::fs::write(&at, b"Jos\xE9").unwrap();
    assert_eq!(room.brings(), Err(at));
}

#[test]
fn a_settings_file_that_cannot_be_read_names_itself_once_the_extension_has_hooks() {
    let room = Room::new();
    let at = room.root().join("settings.json");
    settings(&room.root(), "{ not read");
    assert_eq!(room.brings(), Ok(false), "no extension of tisty");

    extension(&room.root(), "tisty", "tisty", false);
    assert_eq!(room.brings(), Ok(false), "no hooks to ask it about");

    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Err(at.clone()));

    std::fs::write(&at, "").unwrap();
    assert_eq!(room.brings(), Err(at), "an empty file is not json");
}

#[test]
fn an_enablement_file_or_settings_that_are_only_missing_are_not_a_failure() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    assert_eq!(room.brings(), Ok(true));

    settings(&room.root(), "{}");
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn with_no_rules_it_is_enabled_everywhere() {
    for home in ["/home/me", "/", "C:\\Users\\me", "relative/home"] {
        assert!(enabled(&[], Path::new(home)), "{home}");
    }
}

#[test]
fn a_rule_with_a_star_covers_the_folder_and_everything_below() {
    let all = rules(&["!/home/me/*"]);

    assert!(!enabled(&all, Path::new("/home/me")));
    assert!(!enabled(&all, Path::new("/home/me/")));
    assert!(!enabled(&all, Path::new("/home/me/work/app")));
    assert!(enabled(&all, Path::new("/home/you")));
    assert!(enabled(&all, Path::new("/home")));
}

#[test]
fn a_rule_with_no_star_covers_exactly_that_folder() {
    let all = rules(&["!/home/me"]);

    assert!(!enabled(&all, Path::new("/home/me")));
    assert!(!enabled(&all, Path::new("/home/me/")));
    assert!(enabled(&all, Path::new("/home/me/work")));
    assert!(enabled(&all, Path::new("/home")));
    assert!(enabled(&all, Path::new("/home/me2")));
}

#[test]
fn a_star_right_after_the_name_stops_at_the_folders_edge() {
    let all = rules(&["!/home/me*"]);

    assert!(!enabled(&all, Path::new("/home/me")));
    assert!(!enabled(&all, Path::new("/home/me/work")));
    assert!(enabled(&all, Path::new("/home/me2")));
    assert!(enabled(&all, Path::new("/home/mex/work")));
}

#[test]
fn a_rule_shorter_than_the_home_folder_only_covers_it_with_a_star() {
    let home = Path::new("/home/me/deep/down");

    assert!(!enabled(&rules(&["!/home/*"]), home));
    assert!(!enabled(&rules(&["!/*"]), home));
    assert!(!enabled(&rules(&["!*"]), home));
    assert!(enabled(&rules(&["!/home"]), home));
    assert!(enabled(&rules(&["!/home/me/deep"]), home));
}

#[test]
fn a_rule_longer_than_the_home_folder_never_covers_it() {
    let home = Path::new("/home/me");

    assert!(enabled(&rules(&["!/home/me/work/*"]), home));
    assert!(enabled(&rules(&["!/home/me/work"]), home));
    assert!(enabled(&rules(&["!/home/me/w*"]), home));
}

#[test]
fn a_rule_for_a_workspace_leaves_the_home_folder_as_the_earlier_rules_left_it() {
    let home = Path::new("/home/me");

    assert!(enabled(&rules(&["!/home/me/project/*"]), home));
    assert!(!enabled(&rules(&["!/*", "/home/me/project/*"]), home));
    assert!(enabled(&rules(&["/*", "!/home/me/project/*"]), home));
}

#[test]
fn the_last_rule_that_matches_decides() {
    let home = Path::new("/home/me");

    assert!(enabled(&rules(&["!/home/me/*", "/home/me/*"]), home));
    assert!(!enabled(&rules(&["/home/me/*", "!/home/me/*"]), home));
    assert!(!enabled(&rules(&["!/*", "/home/you/*", "!/home/me"]), home));
    assert!(enabled(&rules(&["!/*", "/home/me", "/home/you/*"]), home));
}

#[test]
fn backslashes_and_missing_edge_slashes_are_the_same_as_slashes() {
    let home = Path::new("/home/me");

    assert!(!enabled(&rules(&["!\\home\\me\\*"]), home));
    assert!(!enabled(&rules(&["!home/me"]), home));
    assert!(!enabled(&rules(&["!home/me/"]), home));
    assert!(!enabled(&rules(&["!/home/me/"]), home));
    assert!(!enabled(&rules(&["!home\\me*"]), home));
    assert!(!enabled(&rules(&["!/home/me"]), Path::new("home\\me")));
    assert!(!enabled(&rules(&["!/home/me"]), Path::new("\\home\\me\\")));
}

#[test]
fn a_rule_with_only_a_bang_or_nothing_reaches_no_real_folder() {
    let home = Path::new("/home/me");

    assert!(enabled(&rules(&["!"]), home));
    assert!(enabled(&rules(&[""]), home));
    assert!(!enabled(&rules(&["!"]), Path::new("/")));
    assert!(enabled(&rules(&["!/home/me", ""]), Path::new("/home/me/x")));
}

#[test]
fn the_case_of_a_folder_matters_only_on_windows() {
    let home = Path::new("/home/me");

    assert_eq!(
        enabled(&rules(&["!/HOME/ME/*"]), home),
        !<Current as Facts>::PATHS_FOLD_CASE
    );
    assert_eq!(
        enabled(&rules(&["!/Home/Me"]), home),
        !<Current as Facts>::PATHS_FOLD_CASE
    );
}

#[test]
fn folders_with_letters_beyond_ascii_never_panic_and_match_exactly() {
    let home = Path::new("/home/josé/ñandú");

    assert!(!enabled(&rules(&["!/home/josé/ñandú"]), home));
    assert!(!enabled(&rules(&["!/home/josé/*"]), home));
    assert!(!enabled(&rules(&["!/home/*"]), home));
    assert!(enabled(&rules(&["!/home/jose/*"]), home));
    assert!(enabled(&rules(&["!/home/JOSÉ/*"]), Path::new("/home/josé")));
    assert!(enabled(&rules(&["!/home/jos*"]), Path::new("/home/josé")));
    assert!(enabled(&rules(&["!/home/josé/ñandú/más/*"]), home));
    assert!(enabled(&rules(&["!/ho"]), Path::new("/日本語")));
    assert!(enabled(&rules(&["!/日本語*"]), Path::new("/日本")));
    assert!(!enabled(&rules(&["!/日本*"]), Path::new("/日本/語")));
}

#[test]
fn a_home_folder_with_letters_beyond_ascii_goes_through_the_whole_extension_check() {
    let room = Room::new();
    let home = room.home().join("josé ñandú");
    std::fs::create_dir_all(&home).unwrap();
    let root = home.join(".gemini");
    extension(&root, "tisty", "tisty", true);
    assert_eq!(brings_hooks(&root, &home), Ok(true));

    enablement(&root, &off_for(&home));
    assert_eq!(brings_hooks(&root, &home), Ok(false));

    enablement(&root, OFF_EVERYWHERE);
    assert_eq!(brings_hooks(&root, &home), Ok(false));

    enablement(&root, "{\"tisty\":{\"overrides\":[\"!/jos*\"]}}");
    assert_eq!(brings_hooks(&root, &home), Ok(true));
}

fn broken(root: &Path, folder: &str, hooks: Option<&str>) -> PathBuf {
    let at = root.join("extensions").join(folder);
    put(&at.join("gemini-extension.json"), "{ not read");
    if let Some(text) = hooks {
        put(&at.join("hooks").join("hooks.json"), text);
    }
    at
}

const TISTY_HOOKS: &str = "{\"hooks\":{\"x\":\"tisty hook --client gemini-cli\"}}";

#[test]
fn a_broken_manifest_in_a_folder_named_tisty_names_itself() {
    for folder in ["tisty", "Tisty", "TISTY"] {
        let room = Room::new();
        let at = broken(&room.root(), folder, None);
        assert_eq!(
            room.brings(),
            Err(at.join("gemini-extension.json")),
            "{folder}"
        );
    }
}

#[test]
fn a_broken_manifest_whose_hooks_look_like_tistys_names_itself() {
    let room = Room::new();
    let at = broken(&room.root(), "renamed", Some(TISTY_HOOKS));
    assert_eq!(room.brings(), Err(at.join("gemini-extension.json")));
}

#[test]
fn hooks_that_tell_of_only_one_of_the_two_words_do_not_look_like_tistys() {
    for text in ["{\"hooks\":\"tisty\"}", "{\"hooks\":\"gemini-cli\"}", "{}"] {
        let room = Room::new();
        broken(&room.root(), "other", Some(text));
        assert_eq!(room.brings(), Ok(false), "{text}");
    }
}

#[test]
fn a_broken_manifest_that_does_not_look_like_tistys_is_skipped_and_a_valid_one_is_found() {
    let room = Room::new();
    broken(&room.root(), "unrelated", Some("{\"hooks\":{}}"));
    broken(&room.root(), "bare", None);
    assert_eq!(room.brings(), Ok(false));

    let good = extension(&room.root(), "elsewhere", "tisty", true);
    assert_eq!(room.brings(), Ok(true));
    assert_eq!(
        tisty_content(&room.root().join("extensions")),
        Ok(Some(good))
    );
}

#[test]
fn a_valid_tisty_extension_wins_over_a_broken_one_that_looks_like_it() {
    let room = Room::new();
    broken(&room.root(), "tisty-old", Some(TISTY_HOOKS));
    let good = extension(&room.root(), "tisty", "tisty", true);

    assert_eq!(
        tisty_content(&room.root().join("extensions")),
        Ok(Some(good))
    );
    assert_eq!(room.brings(), Ok(true));
}

#[test]
fn only_a_broken_one_that_looks_like_tistys_is_an_error() {
    let room = Room::new();
    let at = broken(&room.root(), "tisty-old", Some(TISTY_HOOKS));

    assert_eq!(
        tisty_content(&room.root().join("extensions")),
        Err(at.join("gemini-extension.json"))
    );
}

#[test]
fn it_counts_when_enabled_somewhere_or_when_nothing_turns_off_the_home_folder_and_below() {
    let room = Room::new();
    let home = room.home();
    let h = slashed(&home);
    let drive = home_drive(&home).unwrap_or_else(|| "C:".to_string());
    let other = if drive.eq_ignore_ascii_case("D:") {
        "C:"
    } else {
        "D:"
    };
    let cases: Vec<(Vec<String>, bool)> = vec![
        (rules(&[]), true),
        (rules(&[&format!("!{h}/*")]), false),
        (rules(&["!/*"]), false),
        (rules(&["!/*", "/proj/*"]), true),
        (rules(&["/proj/*", "!/*"]), true),
        (
            rules(&[&format!("!{drive}/*")]),
            !<Current as Facts>::PATHS_FOLD_CASE,
        ),
        (
            rules(&[&format!("!{}\\*", drive.to_lowercase())]),
            !<Current as Facts>::PATHS_FOLD_CASE,
        ),
        (
            rules(&[&format!("!{drive}/*"), &format!("{other}/proj/*")]),
            true,
        ),
        (rules(&["!C:/Users/me/*"]), true),
        (rules(&["!/home/*"]), true),
        (rules(&["!/home/me/"]), true),
        (rules(&["!/"]), true),
        (rules(&[&gemini_rule(&home)]), false),
        (rules(&[&gemini_rule(&home).replace('/', "\\")]), false),
        (
            rules(&[&gemini_rule(&home).to_uppercase()]),
            !<Current as Facts>::PATHS_FOLD_CASE,
        ),
        (rules(&[&format!("!{h}/")]), true),
        (rules(&[&format!("!{h}/proyecto/*")]), true),
        (rules(&[&format!("!{h}/*"), "/otra/proj/*"]), true),
        (rules(&[&format!("!{h}/*"), &format!("{h}/*")]), true),
        (
            rules(&[&format!("{h}/proyecto/*"), &format!("!{h}/*")]),
            true,
        ),
        (
            rules(&[&format!("!{h}/*"), &format!("{h}/proyecto/*")]),
            true,
        ),
    ];
    for (all, expected) in cases {
        assert_eq!(counts(&all, &home), expected, "{all:?}");
    }
}

#[test]
fn a_drive_rule_for_another_drive_never_turns_the_home_off() {
    let room = Room::new();
    let home = room.home();
    let h = slashed(&home);
    let drive = home_drive(&home).unwrap_or_else(|| "C:".to_string());
    let other = if drive.eq_ignore_ascii_case("D:") {
        "C:"
    } else {
        "D:"
    };

    assert!(counts(&rules(&[&format!("!{other}/*")]), &home));
    assert!(counts(
        &rules(&[&format!("!{other}/*"), &format!("{h}/proyecto/*")]),
        &home
    ));
    assert!(!counts(
        &rules(&[&format!("!{other}/*"), &format!("!{h}/*")]),
        &home
    ));
}

#[test]
fn a_rule_of_a_parent_folder_with_a_star_turns_the_home_off() {
    let room = Room::new();
    let home = room.home();
    let parent = slashed(home.parent().unwrap());

    assert!(!counts(&rules(&[&format!("!{parent}*")]), &home));
    assert!(!counts(
        &rules(&[&format!("!/{}/*", parent.trim_matches('/'))]),
        &home
    ));
    assert!(counts(&rules(&[&format!("!{parent}")]), &home));
}

#[test]
fn what_gemini_writes_when_it_disables_the_extension_turns_the_home_off() {
    let room = Room::new();
    extension(&room.root(), "tisty", "tisty", true);
    let home = room.home();
    let written = gemini_rule(&home);
    let said = |rule: &str| {
        format!(
            "{{\"tisty\":{{\"overrides\":[{}]}}}}",
            serde_json::to_string(rule).unwrap()
        )
    };

    enablement(&room.root(), &said(&written));
    assert_eq!(room.brings(), Ok(false), "{written}");

    enablement(&room.root(), &said(&written.replace('/', "\\")));
    assert_eq!(room.brings(), Ok(false), "backslashes");

    enablement(&room.root(), &said(&written.to_uppercase()));
    assert_eq!(
        room.brings(),
        Ok(!<Current as Facts>::PATHS_FOLD_CASE),
        "other letter case"
    );

    enablement(&room.root(), &said(&format!("!{}/", slashed(&home))));
    assert_eq!(room.brings(), Ok(true), "only the exact folder");

    enablement(
        &room.root(),
        &said(&format!("!{}/proyecto/*", slashed(&home))),
    );
    assert_eq!(room.brings(), Ok(true), "a folder below");

    enablement(
        &room.root(),
        &format!(
            "{{\"tisty\":{{\"overrides\":[{},\"/otra/proj/*\"]}}}}",
            serde_json::to_string(&written).unwrap()
        ),
    );
    assert_eq!(room.brings(), Ok(true), "on for another path");
}

#[cfg(not(windows))]
#[test]
fn a_drive_rule_means_nothing_off_windows() {
    let room = Room::new();
    let home = room.home();
    let h = slashed(&home);

    assert_eq!(home_drive(&home), None);
    assert!(counts(&rules(&["!C:/*"]), &home));
    assert!(!counts(&rules(&["!C:/*", &format!("!{h}/*")]), &home));
}

#[cfg(windows)]
#[test]
fn the_homes_drive_rule_turns_it_off_in_any_letter_case() {
    let room = Room::new();
    let home = room.home();
    let drive = home_drive(&home).unwrap();

    for letter in [drive.to_lowercase(), drive.to_uppercase()] {
        assert!(!counts(&rules(&[&format!("!{letter}\\*")]), &home));
        assert!(!counts(&rules(&[&format!("!{letter}/*")]), &home));
    }
}

#[test]
fn synthetic_linux_and_macos_home_folders_are_turned_off_by_their_own_star_rule() {
    let linux = Path::new("/home/me");
    let mac = Path::new("/Users/me");

    assert!(!counts(&rules(&["!/home/me/*"]), linux));
    assert!(!counts(&rules(&["!/Users/me/*"]), mac));
    assert!(counts(&rules(&["!/home/me/proyecto/*"]), linux));
    assert!(counts(&rules(&["!/home/me/*", "/srv/proj/*"]), linux));
}
