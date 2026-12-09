use std::path::{Path, PathBuf};

use super::*;
use crate::wiring::places::Os;
use crate::wiring::{Mend, Stuck, catalog, hook_at, mend_at, unhook_at, unwire_at, wire_at};

#[cfg(windows)]
const HOST: (Os, &str, &str) = (Os::Windows, "C:\\New\\tisty.exe", "C:\\NoSuch\\tisty.exe");
#[cfg(not(windows))]
const HOST: (Os, &str, &str) = (Os::Linux, "/New/tisty", "/NoSuch/tisty");
const NEW: &str = HOST.1;
const OLD: &str = HOST.2;
const FOREIGN: &str = "export const Mine = async () => ({});\n";

fn client(id: &str) -> catalog::Client {
    catalog::all().into_iter().find(|it| it.id == id).unwrap()
}

fn here(home: &Path, command: &str) -> Place {
    Place {
        distro: None,
        os: HOST.0,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: command.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn folder(home: &Path) -> PathBuf {
    home.join(".config").join("opencode").join("plugins")
}

fn tisty_js(home: &Path) -> PathBuf {
    folder(home).join("tisty.js")
}

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn text(at: &Path) -> String {
    std::fs::read_to_string(at).unwrap()
}

fn hook(home: &Path, command: &str) -> Result<(), Stuck> {
    hook_at(&client("opencode"), &here(home, command))
}

fn unhook(home: &Path, command: &str) -> Result<(), Stuck> {
    unhook_at(&client("opencode"), &here(home, command))
}

fn wire(home: &Path, command: &str) -> PathBuf {
    let place = here(home, command);
    let client = client("opencode");
    let at = client.file(&place).unwrap();
    wire_at(&client, &place, &at).unwrap();
    at
}

fn asking(program: &str) -> Mend {
    Mend {
        hooks: vec![program.to_string()],
        ..Mend::default()
    }
}

#[test]
fn opencode_is_the_plugin_and_every_other_hooked_client_is_json() {
    assert_eq!(Hooked::of("opencode"), Some(Hooked::Plugin));
    assert_eq!(Hooked::of("devin"), Some(Hooked::Json(Kind::Devin)));
    assert_eq!(Hooked::of("claude-code"), Some(Hooked::Json(Kind::Claude)));
    assert_eq!(Hooked::of("qwen"), Some(Hooked::Json(Kind::Qwen)));
    assert_eq!(Hooked::of("windsurf"), None);
    assert_eq!(Hooked::of("nobody"), None);
    assert_eq!(Hooked::of(""), None);
    assert_eq!(Hooked::of("OpenCode"), None);
    assert_eq!(Hooked::of("kilo"), None);
}

#[test]
fn the_plugin_is_taken_out_whole_and_is_gone_only_when_it_was_something_and_now_is_nothing() {
    let was = plugin::written(NEW);

    assert_eq!(Hooked::Plugin.taken_away(&was, None), Some(String::new()));
    assert_eq!(Hooked::Plugin.taken_away("", None), Some(String::new()));
    assert!(Hooked::Plugin.gone_when(&was, ""));
    assert!(!Hooked::Plugin.gone_when("", ""));
    assert!(!Hooked::Plugin.gone_when(&was, &was));
    assert!(!Hooked::Plugin.gone_when(&was, " "));
    assert!(!Hooked::Json(Kind::Devin).gone_when("{}", "{}"));
}

#[test]
fn the_plugin_answers_each_question_about_its_file_the_way_its_module_does() {
    let tmp = tempfile::tempdir().unwrap();
    let place = here(tmp.path(), NEW);
    let ours = plugin::written(OLD);

    assert_eq!(Hooked::Plugin.file(&place), Some(tisty_js(tmp.path())));
    assert!(Hooked::Plugin.hooked(&ours));
    assert!(!Hooked::Plugin.hooked(FOREIGN));
    assert!(Hooked::Plugin.apart_here(FOREIGN, &place));
    assert!(!Hooked::Plugin.apart_here(&ours, &place));
    assert!(!Hooked::Plugin.apart_here("", &place));
    assert_eq!(
        Hooked::Plugin.with("", &place, true),
        Some(plugin::written(NEW))
    );
    assert_eq!(Hooked::Plugin.with(FOREIGN, &place, true), None);
    assert_eq!(
        Hooked::Plugin.repointed(&ours, &place, &[OLD.to_string()]),
        Some(plugin::written(NEW))
    );
    assert_eq!(
        Hooked::Plugin.without_those(&ours, &place, &[OLD.to_string()], None),
        None
    );
    assert_eq!(
        Hooked::Plugin.theirs_repointed("mine".to_string(), &place, &[OLD.to_string()]),
        "mine"
    );
}

#[test]
fn hooking_then_unhooking_opencode_creates_then_deletes_its_plugin_and_leaves_another() {
    let tmp = tempfile::tempdir().unwrap();
    let other = folder(tmp.path()).join("mine.js");
    put(&other, FOREIGN);

    hook(tmp.path(), NEW).unwrap();

    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(NEW));
    assert_eq!(text(&other), FOREIGN);
    let seen = plugin::seen(&here(tmp.path(), NEW)).unwrap();
    assert!(seen.on && !seen.apart && !seen.lacks_before && seen.stray.is_empty());

    unhook(tmp.path(), NEW).unwrap();

    assert!(!tisty_js(tmp.path()).exists());
    assert_eq!(text(&other), FOREIGN);
    assert!(!plugin::seen(&here(tmp.path(), NEW)).unwrap().on);
}

#[test]
fn hooking_opencode_twice_leaves_the_same_plugin_and_unhooking_twice_is_quiet() {
    let tmp = tempfile::tempdir().unwrap();

    hook(tmp.path(), NEW).unwrap();
    hook(tmp.path(), NEW).unwrap();

    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(NEW));
    unhook(tmp.path(), NEW).unwrap();
    unhook(tmp.path(), NEW).unwrap();
    assert!(!tisty_js(tmp.path()).exists());
}

#[test]
fn hooking_opencode_again_from_another_tisty_rewrites_the_program() {
    let tmp = tempfile::tempdir().unwrap();
    hook(tmp.path(), OLD).unwrap();

    hook(tmp.path(), NEW).unwrap();

    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(NEW));
}

#[test]
fn unhooking_opencode_with_no_plugin_creates_nothing() {
    let tmp = tempfile::tempdir().unwrap();

    unhook(tmp.path(), NEW).unwrap();

    assert!(!folder(tmp.path()).exists());
}

#[test]
fn unwiring_opencode_removes_its_mcp_server_and_its_plugin() {
    let tmp = tempfile::tempdir().unwrap();
    let other = folder(tmp.path()).join("mine.js");
    put(&other, FOREIGN);
    let at = wire(tmp.path(), NEW);
    hook(tmp.path(), NEW).unwrap();
    assert!(tisty_js(tmp.path()).exists());
    assert!(text(&at).contains("tisty"));

    unwire_at(&client("opencode"), &here(tmp.path(), NEW), &at).unwrap();

    assert!(!tisty_js(tmp.path()).exists());
    assert_eq!(text(&other), FOREIGN);
    assert!(!at.exists(), "the file Tisty made goes with it");
    for end in ["before-tisty", "before-tisty-last"] {
        assert!(!folder(tmp.path()).join(format!("tisty.js.{end}")).exists());
    }
}

#[test]
fn unwiring_opencode_without_a_plugin_creates_no_plugin() {
    let tmp = tempfile::tempdir().unwrap();
    let at = wire(tmp.path(), NEW);

    unwire_at(&client("opencode"), &here(tmp.path(), NEW), &at).unwrap();

    assert!(!folder(tmp.path()).exists());
}

#[test]
fn a_foreign_tisty_js_makes_hooking_fail_and_is_never_written_over_or_deleted() {
    let tmp = tempfile::tempdir().unwrap();
    put(&tisty_js(tmp.path()), FOREIGN);

    let hooked = hook(tmp.path(), NEW);

    assert!(matches!(hooked, Err(Stuck::HooksApart(_))), "{hooked:?}");
    assert_eq!(text(&tisty_js(tmp.path())), FOREIGN);

    unhook(tmp.path(), NEW).unwrap();
    assert_eq!(text(&tisty_js(tmp.path())), FOREIGN);

    let at = wire(tmp.path(), NEW);
    unwire_at(&client("opencode"), &here(tmp.path(), NEW), &at).unwrap();
    assert_eq!(text(&tisty_js(tmp.path())), FOREIGN);
    let seen = plugin::seen(&here(tmp.path(), NEW)).unwrap();
    assert!(seen.apart && !seen.on);
}

#[test]
fn mending_repoints_the_plugin_when_the_program_moved_and_nothing_else() {
    let tmp = tempfile::tempdir().unwrap();
    let other = folder(tmp.path()).join("mine.js");
    put(&other, FOREIGN);
    hook(tmp.path(), OLD).unwrap();
    let place = here(tmp.path(), NEW);
    let before = plugin::seen(&place).unwrap();
    assert_eq!(before.stray.len(), 1);
    assert!(before.stray[0].gone);
    let client = client("opencode");
    let at = client.file(&place).unwrap();

    let (connection, hooks) = mend_at(&client, &place, &at, &asking(OLD));

    assert!(connection.is_none() && hooks.is_none(), "{hooks:?}");
    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(NEW));
    assert_eq!(text(&other), FOREIGN);
    assert!(plugin::seen(&place).unwrap().stray.is_empty());

    let (_, again) = mend_at(&client, &place, &at, &asking(OLD));
    assert!(again.is_some(), "nothing is left to mend");
    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(NEW));
}

#[test]
fn mending_never_touches_a_foreign_tisty_js() {
    let tmp = tempfile::tempdir().unwrap();
    put(&tisty_js(tmp.path()), FOREIGN);
    let place = here(tmp.path(), NEW);
    let client = client("opencode");
    let at = client.file(&place).unwrap();

    let (_, hooks) = mend_at(&client, &place, &at, &asking(OLD));

    assert!(hooks.is_some());
    assert_eq!(text(&tisty_js(tmp.path())), FOREIGN);
}

#[test]
fn mending_a_plugin_that_names_another_program_than_the_one_asked_leaves_it() {
    let tmp = tempfile::tempdir().unwrap();
    hook(tmp.path(), OLD).unwrap();
    let place = here(tmp.path(), NEW);
    let client = client("opencode");
    let at = client.file(&place).unwrap();

    let (_, hooks) = mend_at(&client, &place, &at, &asking("/somewhere/else/tisty"));

    assert!(hooks.is_some());
    assert_eq!(text(&tisty_js(tmp.path())), plugin::written(OLD));
}

#[test]
fn the_plugin_follows_the_skill_use_setting_through_hooked() {
    let tmp = tempfile::tempdir().unwrap();
    let place = here(tmp.path(), NEW);
    let on = plugin::written_with(NEW, true);
    let off = plugin::written_with(NEW, false);

    assert_eq!(Hooked::Plugin.with("", &place, true), Some(on.clone()));
    assert_eq!(Hooked::Plugin.with("", &place, false), Some(off.clone()));
    assert_eq!(
        Hooked::Plugin.refreshed(&on, &place, false),
        Some(off.clone())
    );
    assert_eq!(
        Hooked::Plugin.refreshed(&off, &place, true),
        Some(on.clone())
    );
    assert_eq!(Hooked::Plugin.refreshed(&on, &place, true), None);
    assert_eq!(Hooked::Plugin.refreshed(&off, &place, false), None);
    assert_eq!(
        Hooked::Plugin.repointed(
            &plugin::written_with(OLD, false),
            &place,
            &[OLD.to_string()]
        ),
        Some(off)
    );
}
