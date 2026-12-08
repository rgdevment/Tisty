use super::*;

fn nowhere() -> PathBuf {
    match cfg!(windows) {
        true => PathBuf::from(r"X:\Nowhere"),
        false => PathBuf::from("/nowhere"),
    }
}

fn home() -> PathBuf {
    nowhere().join("Person")
}

fn docs() -> PathBuf {
    home().join("Documents")
}

fn here() -> Here {
    Here {
        home: Some(home()),
        temp: nowhere().join("scratch"),
    }
}

trait Folder {
    fn outside(&self, said: &str, cwd: &str) -> Option<PathBuf>;
    fn outside_in_shell(&self, said: &str, cwd: &str) -> Option<PathBuf>;
}

impl Folder for Here {
    fn outside(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        let file = self.left_outside(said, cwd)?;
        file.parent().map(Path::to_path_buf)
    }

    fn outside_in_shell(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        let file = self.left_outside_in_shell(said, cwd)?;
        file.parent().map(Path::to_path_buf)
    }
}

fn said(at: &Path) -> String {
    at.display().to_string()
}

fn asks(name: &str) -> Option<PathBuf> {
    here().outside(&said(&docs().join(name)), "")
}

fn markers() -> Vec<&'static str> {
    HELD_BY.to_vec()
}

#[test]
fn a_new_text_file_in_a_plain_folder_asks_for_that_folder() {
    for name in [
        "a.md",
        "a.markdown",
        "a.txt",
        "a.rst",
        "a.adoc",
        "a.org",
        "A.MD",
        "Notes.TXT",
        "plan.v2.md",
        "handoff",
        "notes",
        "todo",
        "plan",
        "prompt",
        "brief",
        "Handoff",
    ] {
        assert_eq!(asks(name), Some(docs()), "{name}");
    }
}

#[test]
fn a_file_that_is_not_prose_never_asks() {
    for name in [
        "a.rs",
        "a.json",
        "a.html",
        "a.png",
        "a.toml",
        "a.md.bak",
        "Makefile",
        "README",
        "other",
        "notes.rs",
        "todo.json",
        "",
    ] {
        assert_eq!(asks(name), None, "{name:?}");
    }
}

#[test]
fn a_text_file_a_program_reads_never_asks() {
    for name in [
        "README.md",
        "readme.txt",
        "README",
        "LICENSE.txt",
        "LICENSE.md",
        "CHANGELOG.md",
        "requirements-dev.txt",
        "requirements.txt",
        "CLAUDE.md",
        "AGENTS.md",
        "GEMINI.md",
        "SKILL.md",
        "MEMORY.md",
        "robots.txt",
        "CMakeLists.txt",
        "llms.txt",
        "constraints.txt",
        "claude.md",
        "readme-first.md",
    ] {
        assert_eq!(asks(name), None, "{name}");
    }
}

#[test]
fn a_folder_set_apart_never_asks() {
    let here = Here {
        home: Some(home()),
        temp: docs().join("scratch"),
    };
    for folder in [
        docs().join(".claude"),
        docs().join(".hidden").join("deep"),
        docs().join("node_modules"),
        docs().join("target"),
        docs().join("vendor"),
        docs().join("site-packages"),
        docs().join("AppData"),
        docs().join("appdata").join("Local"),
        docs().join("ProgramData"),
        docs().join("Program Files"),
        docs().join("Program Files (x86)"),
        docs().join("tmp"),
        docs().join("Temp"),
        docs().join("scratch"),
        docs().join("scratch").join("deeper"),
    ] {
        let at = said(&folder.join("a.md"));
        assert_eq!(here.outside(&at, ""), None, "{folder:?}");
    }
}

#[test]
fn a_folder_another_session_leaves_notes_in_asks_even_under_a_folder_set_apart() {
    let under_appdata = docs()
        .join("AppData")
        .join("Local")
        .join(LEFT_BETWEEN_SESSIONS);
    let under_dot = docs().join(".config").join(LEFT_BETWEEN_SESSIONS);
    for side in [under_appdata, under_dot] {
        let at = said(&side.join("a.md"));
        assert_eq!(here().outside(&at, ""), Some(side.clone()), "{side:?}");
        let below = said(&side.join("local_1").join("a.md"));
        assert_eq!(
            here().outside(&below, ""),
            Some(side.join("local_1")),
            "{side:?}"
        );
    }
}

#[test]
fn a_notes_folder_is_found_whatever_its_letter_case() {
    let side = docs().join("AppData").join("Side-Session-Notes");
    assert_eq!(
        here().outside(&said(&side.join("a.md")), ""),
        Some(side.clone())
    );
}

#[test]
fn a_notes_folder_under_the_systems_own_home_folder_is_not_set_apart() {
    let side = home().join("Library").join("x").join(LEFT_BETWEEN_SESSIONS);
    let other = home().join("Library").join("x");
    assert!(here().set_apart_with(&other, &["Library"]));
    assert!(!here().set_apart_with(&side, &["Library"]));
    assert!(!here().set_apart_with(&side, &[]));
}

#[test]
fn a_notes_folder_inside_temp_or_a_project_is_still_let_through() {
    let temp_side = nowhere().join("scratch").join(LEFT_BETWEEN_SESSIONS);
    assert_eq!(here().outside(&said(&temp_side.join("a.md")), ""), None);

    let tmp = tempfile::tempdir().unwrap();
    let project = tmp.path().join("proj");
    let side = project.join(LEFT_BETWEEN_SESSIONS);
    std::fs::create_dir_all(project.join(".git")).unwrap();
    let here = Here {
        home: Some(tmp.path().to_path_buf()),
        temp: nowhere().join("scratch"),
    };
    assert_eq!(here.outside(&said(&side.join("a.md")), ""), None);
}

#[test]
fn a_system_folder_never_asks_off_windows() {
    if cfg!(windows) {
        return;
    }
    for folder in [
        "/etc",
        "/usr/share",
        "/var/log",
        "/opt/x",
        "/private/x",
        "/Library/x",
    ] {
        assert_eq!(
            here().outside(&format!("{folder}/a.md"), ""),
            None,
            "{folder}"
        );
    }
}

#[test]
fn a_file_that_already_exists_never_asks_even_in_a_notes_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let side = tmp.path().join(LEFT_BETWEEN_SESSIONS);
    std::fs::create_dir_all(&side).unwrap();
    std::fs::write(side.join("old.md"), "x").unwrap();
    let here = Here {
        home: Some(tmp.path().to_path_buf()),
        temp: nowhere().join("scratch"),
    };

    assert_eq!(here.outside(&said(&side.join("old.md")), ""), None);
    assert_eq!(here.outside(&said(&side.join("new.md")), ""), Some(side));
}

#[test]
fn a_pr_body_file_is_let_through_whatever_its_case_or_folder() {
    for name in [
        "notes/handover.pr.md",
        "X.PR.MD",
        "Body.Pr.Md",
        "deep/er/body.pr.md",
    ] {
        assert_eq!(asks(name), None, "{name}");
    }
}

#[test]
fn a_real_pr_body_name_is_let_through() {
    for name in [
        "pr-review-fixes.md",
        "PR-233.md",
        "x-body.md",
        "x.pr.md",
        "pr-1-title.txt",
    ] {
        assert_eq!(asks(name), None, "{name}");
    }
}

#[test]
fn a_note_that_only_mentions_a_pr_still_asks() {
    for name in [
        "pr233-body-relay-compile-out.md",
        "auditoria-textos-pr7.md",
        "pr8b-textos-para-mario.md",
        "pr.md",
        "x-title.md",
    ] {
        assert_eq!(asks(name), Some(docs()), "{name}");
    }
}

#[test]
fn a_file_only_resembling_a_pr_body_still_asks() {
    for name in ["pr.md", "x.pr.txt", "xpr.md", "x.pr.markdown"] {
        assert_eq!(asks(name), Some(docs()), "{name}");
    }
}

#[test]
fn a_plain_note_outside_a_project_still_asks() {
    assert_eq!(asks("notes.md"), Some(docs()));
}

#[test]
fn a_relative_path_is_placed_from_the_folder_it_runs_in() {
    let here = here();
    let cwd = said(&docs());
    for (path, expected) in [
        ("a.md", Some(docs())),
        ("./a.md", Some(docs())),
        ("sub/a.md", Some(docs().join("sub"))),
        ("../a.md", Some(home())),
        ("sub/../a.md", Some(docs())),
        ("../Other/a.md", Some(home().join("Other"))),
    ] {
        assert_eq!(here.outside(path, &cwd), expected, "{path}");
    }
}

#[test]
fn a_relative_path_with_no_folder_to_run_from_is_never_placed() {
    let here = here();
    assert_eq!(here.outside("a.md", ""), None);
    assert_eq!(here.outside("a.md", "relative/dir"), None);
    assert_eq!(here.outside("", &said(&docs())), None);
}

#[test]
fn an_absolute_path_ignores_the_folder_it_runs_in() {
    let at = said(&docs().join("a.md"));
    assert_eq!(here().outside(&at, "relative/dir"), Some(docs()));
    assert_eq!(here().outside(&at, &said(&nowhere())), Some(docs()));
}

#[test]
fn a_folder_the_person_keeps_a_project_in_claims_what_is_under_it() {
    let tmp = tempfile::tempdir().unwrap();
    for marker in markers() {
        let project = tmp.path().join(format!("project-{marker}"));
        let deep = project.join("a").join("b");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(project.join(marker), "x").unwrap();
        let here = Here {
            home: Some(tmp.path().to_path_buf()),
            temp: nowhere().join("scratch"),
        };

        assert!(here.held(&project), "{marker}");
        assert!(here.held(&project.join("a")), "{marker}");
        assert!(here.held(&deep), "{marker}");
    }
}

#[test]
fn a_folder_with_no_project_above_it_claims_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let deep = tmp.path().join("a").join("b");
    std::fs::create_dir_all(&deep).unwrap();
    let here = Here {
        home: Some(tmp.path().to_path_buf()),
        temp: nowhere().join("scratch"),
    };

    assert!(!here.held(&deep));
    assert!(!here.held(tmp.path()));
}

#[test]
fn the_persons_own_folder_claims_nothing_but_a_folder_in_it_does() {
    let tmp = tempfile::tempdir().unwrap();
    let sub = tmp.path().join("sub");
    let deep = sub.join("deep");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(tmp.path().join(".git")).unwrap();
    let here = Here {
        home: Some(tmp.path().to_path_buf()),
        temp: nowhere().join("scratch"),
    };

    assert!(!here.held(tmp.path()));
    assert!(!here.held(&sub));
    assert!(!here.held(&deep));

    std::fs::create_dir_all(sub.join(".git")).unwrap();

    assert!(here.held(&sub));
    assert!(here.held(&deep));
    assert!(!here.held(tmp.path()));
}

#[test]
fn without_a_home_what_is_above_still_claims() {
    let tmp = tempfile::tempdir().unwrap();
    let deep = tmp.path().join("a");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(tmp.path().join("Cargo.toml"), "x").unwrap();
    let here = Here {
        home: None,
        temp: nowhere().join("scratch"),
    };

    assert!(here.held(&deep));
}

#[cfg(windows)]
#[test]
fn the_persons_folder_is_compared_ignoring_case_on_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let sub = tmp.path().join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(tmp.path().join("package.json"), "x").unwrap();
    let shouted = PathBuf::from(tmp.path().display().to_string().to_uppercase());
    let stated = |home: PathBuf| Here {
        home: Some(home),
        temp: nowhere().join("scratch"),
    };

    assert!(!stated(shouted).held(&sub));
    assert!(stated(nowhere()).held(&sub));
}

#[cfg(windows)]
#[test]
fn a_path_of_another_shell_is_read_as_a_disk_on_windows() {
    for said in [
        "/c/Person/a.md",
        "/C/Person/a.md",
        "/mnt/c/Person/a.md",
        "/c:/Person/a.md",
        "C:/Person/a.md",
        "C:\\Person\\a.md",
    ] {
        assert_eq!(
            here().outside(said, ""),
            Some(PathBuf::from(r"C:\Person")),
            "{said}"
        );
    }
}

#[cfg(windows)]
#[test]
fn a_path_that_cannot_be_placed_is_never_asked_about_on_windows() {
    for said in [
        "/home/x/a.md",
        "/a.md",
        "/mnt/a.md",
        "\\\\server\\share\\a.md",
        "//server/share/a.md",
    ] {
        assert_eq!(here().outside(said, ""), None, "{said}");
    }
}

#[test]
fn a_shell_word_for_the_persons_folder_is_filled_in_before_it_is_placed() {
    for said in [
        "~/Documents/a.md",
        "$HOME/Documents/a.md",
        "${HOME}/Documents/a.md",
        "$home/Documents/a.md",
        "$env:USERPROFILE/Documents/a.md",
        "${env:USERPROFILE}/Documents/a.md",
        "%USERPROFILE%/Documents/a.md",
    ] {
        assert_eq!(here().outside_in_shell(said, ""), Some(docs()), "{said}");
    }
    assert_eq!(here().outside_in_shell("~/a.md", ""), Some(home()));
    assert_eq!(here().outside_in_shell("a.md", "~/Documents"), Some(docs()));
    assert_eq!(here().outside_in_shell("a.md", "~"), Some(home()));
}

#[cfg(windows)]
#[test]
fn a_shell_word_for_the_persons_folder_is_filled_in_with_backslashes_on_windows() {
    for said in [
        "~\\Documents\\a.md",
        "$env:USERPROFILE\\Documents\\a.md",
        "%USERPROFILE%\\Documents\\a.md",
        "%userprofile%\\Documents\\a.md",
    ] {
        assert_eq!(here().outside_in_shell(said, ""), Some(docs()), "{said}");
    }
}

#[test]
fn a_shell_word_that_cannot_be_filled_in_is_never_asked_about() {
    for said in [
        "$OTHER/a.md",
        "*.md",
        "?.md",
        "`x`.md",
        "~other/a.md",
        "$HOME2/a.md",
        "%OTHER%/a.md",
        "$HOME/*.md",
        "~/$X/a.md",
    ] {
        assert_eq!(here().outside_in_shell(said, ""), None, "{said}");
    }
}

#[test]
fn a_word_for_the_persons_folder_with_no_home_is_never_asked_about() {
    let homeless = Here {
        home: None,
        temp: nowhere().join("scratch"),
    };
    assert_eq!(homeless.outside_in_shell("~/Documents/a.md", ""), None);
    assert_eq!(homeless.outside_in_shell("$HOME/a.md", ""), None);
    let plain = said(&docs().join("a.md"));
    assert_eq!(homeless.outside_in_shell(&plain, ""), Some(docs()));
}

#[test]
fn a_path_with_no_shell_word_is_placed_as_it_is_in_a_shell() {
    let at = said(&docs().join("a.md"));
    assert_eq!(here().outside_in_shell(&at, ""), Some(docs()));
    assert_eq!(
        here().outside_in_shell("a.md", &said(&docs())),
        Some(docs())
    );
}

#[test]
fn only_a_relative_path_depends_on_where_the_command_runs() {
    for (said, depends) in [
        ("a.md", true),
        ("sub/a.md", true),
        ("./a.md", true),
        ("../a.md", true),
        ("~/a.md", false),
        ("~", false),
        ("$HOME/a.md", false),
        ("${HOME}/a.md", false),
        ("$env:USERPROFILE/a.md", false),
        ("%USERPROFILE%/a.md", false),
        ("$home/a.md", false),
    ] {
        assert_eq!(depends_on_where_it_runs(said), depends, "{said}");
    }
    assert!(!depends_on_where_it_runs(&said(&docs().join("a.md"))));
}

struct World {
    _tmp: tempfile::TempDir,
    here: Here,
}

impl World {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let temp = tmp.path().join("temp");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&temp).unwrap();
        let here = Here {
            home: Some(home),
            temp,
        };
        Self { _tmp: tmp, here }
    }

    fn home(&self) -> PathBuf {
        self.here.home.clone().unwrap()
    }

    fn folder(&self, under: &Path, marker: Option<&str>) -> PathBuf {
        std::fs::create_dir_all(under).unwrap();
        if let Some(marker) = marker {
            match marker {
                ".git" => std::fs::create_dir_all(under.join(marker)).unwrap(),
                _ => std::fs::write(under.join(marker), "x").unwrap(),
            }
        }
        under.to_path_buf()
    }

    fn works(&self, at: &Path) -> bool {
        self.here.is_project_work(&said(at), "")
    }
}

#[test]
fn a_file_in_a_folder_holding_a_project_marker_is_project_work() {
    for marker in [".git", "Cargo.toml", "package.json"] {
        let world = World::new();
        let project = world.folder(&world.home().join("code").join("repo"), Some(marker));
        let deep = world.folder(&project.join("src").join("deep"), None);

        assert!(world.works(&project.join("a.rs")), "{marker}");
        assert!(world.works(&deep.join("a.rs")), "{marker}");
    }
}

#[test]
fn a_file_under_the_temp_folder_is_not_project_work_even_inside_a_git_folder() {
    let world = World::new();
    let scratch = world.folder(&world.here.temp.join("scratch"), Some(".git"));

    assert!(!world.works(&scratch.join("a.py")));
    assert!(!world.works(&world.here.temp.join("a.py")));
}

#[test]
fn a_file_under_a_dot_folder_in_the_home_is_not_project_work_even_if_it_holds_git() {
    let world = World::new();
    let claude = world.folder(&world.home().join(".claude"), Some(".git"));
    let memory = world.folder(&claude.join("projects").join("x").join("memory"), None);

    assert!(!world.works(&memory.join("MEMORY.md")));
    assert!(!world.works(&claude.join("settings.json")));
    for name in [".codex", ".agents"] {
        let own = world.folder(&world.home().join(name).join("skills"), Some("Cargo.toml"));
        assert!(!world.works(&own.join("a.md")), "{name}");
    }
}

#[test]
fn a_file_in_a_plain_folder_outside_any_project_is_not_project_work() {
    let world = World::new();
    let plain = world.folder(&world.home().join("loose").join("scripts"), None);

    assert!(!world.works(&plain.join("clean.ps1")));
    assert!(!world.works(&world.home().join("a.ps1")));
}

#[test]
fn a_dot_folder_deeper_than_the_home_is_still_judged_by_its_project() {
    let world = World::new();
    let project = world.folder(&world.home().join("repo"), Some(".git"));
    let hidden = world.folder(&project.join(".github").join("workflows"), None);

    assert!(world.works(&hidden.join("ci.yml")));
}

#[test]
fn a_path_that_cannot_be_placed_counts_as_project_work() {
    let world = World::new();
    assert!(world.here.is_project_work("a.rs", ""));
    assert!(world.here.is_project_work("sub/a.rs", "relative/dir"));
    assert!(
        world
            .here
            .is_project_work("$WORK/a.rs", &said(&world.home()))
    );
    assert!(
        world
            .here
            .is_project_work("%TEMP%/a.rs", &said(&world.home()))
    );
    assert!(world.here.is_project_work("", &said(&world.home())));
}

#[test]
fn a_relative_path_is_judged_from_the_folder_it_runs_in() {
    let world = World::new();
    let project = world.folder(&world.home().join("repo"), Some(".git"));
    let plain = world.folder(&world.home().join("plain"), None);

    assert!(world.here.is_project_work("a.rs", &said(&project)));
    assert!(!world.here.is_project_work("a.rs", &said(&plain)));
}

#[cfg(windows)]
#[test]
fn a_temp_path_written_in_another_letter_case_is_still_under_temp_on_windows() {
    let world = World::new();
    let scratch = world.folder(&world.here.temp.join("Scratch"), Some(".git"));
    let shouted = said(&scratch.join("a.py")).to_uppercase();
    let whispered = said(&scratch.join("a.py")).to_lowercase();

    assert!(!world.here.is_project_work(&shouted, ""));
    assert!(!world.here.is_project_work(&whispered, ""));
}

#[cfg(windows)]
#[test]
fn a_dot_folder_in_the_home_written_in_another_letter_case_is_still_the_agents_own_on_windows() {
    let world = World::new();
    let claude = world.folder(&world.home().join(".Claude"), Some(".git"));
    let shouted = said(&claude.join("a.md")).to_uppercase();

    assert!(!world.here.is_project_work(&shouted, ""));
}

#[test]
fn the_shell_word_for_the_persons_folder_is_filled_in_before_it_is_judged() {
    let world = World::new();
    let project = world.folder(&world.home().join("repo"), Some(".git"));

    assert!(!world.here.is_project_work("$HOME/a.rs", ""));
    assert!(!world.here.is_project_work("~/a.rs", ""));
    assert!(world.here.is_project_work("~/repo/a.rs", ""));
    assert!(world.works(&project.join("a.rs")));
}

#[test]
fn an_absolute_path_under_temp_with_a_short_name_is_not_project_work() {
    let world = World::new();
    let short = world.folder(&world.here.temp.join("PROGRA~1").join("x"), None);

    assert!(!world.works(&short.join("clean.ps1")));
}

#[test]
fn an_absolute_path_in_a_project_with_a_short_name_is_project_work() {
    let world = World::new();
    let project = world.folder(&world.home().join("MARIOH~1").join("repo"), Some(".git"));

    assert!(world.works(&project.join("a.rs")));
}

#[test]
fn a_dot_folder_in_the_home_holding_git_is_project_work() {
    let world = World::new();
    let dotfiles = world.folder(&world.home().join(".dotfiles"), Some(".git"));

    assert!(world.works(&dotfiles.join("a.sh")));
}

#[test]
fn a_dot_folder_in_the_home_holding_git_below_it_is_project_work() {
    let world = World::new();
    let nvim = world.folder(&world.home().join(".config").join("nvim"), Some(".git"));

    assert!(world.works(&nvim.join("init.lua")));
}

#[test]
fn a_dot_folder_in_the_home_under_a_jujutsu_folder_is_project_work() {
    let world = World::new();
    let config = world.folder(&world.home().join(".config"), None);
    std::fs::create_dir_all(config.join(".jj")).unwrap();
    let inner = world.folder(&config.join("x"), None);

    assert!(world.works(&inner.join("a.lua")));
}

#[test]
fn a_dot_folder_in_the_home_with_only_a_manifest_is_not_project_work() {
    let world = World::new();
    let cargo = world.folder(
        &world.home().join(".cargo").join("registry").join("x"),
        Some("Cargo.toml"),
    );
    let vscode = world.folder(
        &world.home().join(".vscode").join("extensions").join("x"),
        Some("package.json"),
    );

    assert!(!world.works(&cargo.join("a.rs")));
    assert!(!world.works(&vscode.join("a.js")));
}

#[test]
fn an_agents_own_folder_holding_git_is_not_project_work() {
    let world = World::new();
    let plugin = world.folder(
        &world.home().join(".claude").join("plugins").join("x"),
        Some(".git"),
    );
    let windsurf = world.folder(
        &world.home().join(".codeium").join("windsurf").join("x"),
        Some(".git"),
    );

    assert!(!world.works(&plugin.join("a.md")));
    assert!(!world.works(&windsurf.join("a.md")));
}

#[test]
fn a_dot_folder_in_the_home_without_any_marker_is_not_project_work() {
    let world = World::new();
    let dotfiles = world.folder(&world.home().join(".dotfiles"), None);

    assert!(!world.works(&dotfiles.join("a.sh")));
}

#[test]
fn what_leaves_is_the_file_and_not_its_folder() {
    let at = docs().join("a.md");
    assert_eq!(here().left_outside(&said(&at), ""), Some(at.clone()));
    assert_eq!(here().left_outside_in_shell(&said(&at), ""), Some(at));
    assert_eq!(
        here().left_outside("a.md", &said(&docs())),
        Some(docs().join("a.md"))
    );
}

#[test]
fn a_word_for_the_persons_folder_is_expanded_where_an_import_names_a_path() {
    for said in [
        "~/Documents/a.md",
        "$HOME/Documents/a.md",
        "%USERPROFILE%/Documents/a.md",
    ] {
        assert_eq!(here().at(said, ""), Some(docs().join("a.md")), "{said}");
    }
}

#[test]
fn a_relative_import_path_joins_the_folder_it_runs_in_and_an_unknown_word_is_nothing() {
    let cwd = said(&docs());

    assert_eq!(here().at("a.md", &cwd), Some(docs().join("a.md")));
    assert_eq!(here().at("$OTHER/a.md", &cwd), None);
    assert_eq!(here().at("a.md", ""), None);
}

#[test]
fn a_page_or_a_table_asks_only_when_its_name_says_it_is_handed_over() {
    for name in [
        "handoff.html",
        "brief.htm",
        "prompt.csv",
        "Handoff.HTML",
        "task-brief.html",
        "session_handoff_2.csv",
        "prompts.html",
        "briefs.csv",
        "HANDOFF-final.htm",
    ] {
        assert_eq!(asks(name), Some(docs()), "{name}");
    }
}

#[test]
fn a_page_or_a_table_with_any_other_name_never_asks() {
    for name in [
        "informe.html",
        "data.csv",
        "debrief.html",
        "briefcase.csv",
        "handoffs-and.json",
        "index.html",
        "page.htm",
        "promptly.csv",
        "handoff.html.bak",
    ] {
        assert_eq!(asks(name), None, "{name}");
    }
}

#[test]
fn only_a_name_with_the_word_is_handed_over() {
    for (name, expected) in [
        ("handoff.md", true),
        ("my-brief.txt", true),
        ("prompts", true),
        ("notes.md", false),
        ("debrief.md", false),
    ] {
        assert_eq!(is_handed_over(Path::new(name)), expected, "{name}");
    }
}
