use super::*;
use jiff::Timestamp;

fn recent(branch: Option<&str>, uncommitted: u32, ahead: u32, upstream: Upstream) -> Recent {
    Recent {
        computer: Computer::Here,
        repo: None,
        client: None,
        task: None,
        branch: branch.map(str::to_string),
        commit: Some("a1b2c3d".into()),
        uncommitted,
        ahead,
        behind: 0,
        upstream,
        checked: Timestamp::now(),
        last: Timestamp::now(),
        open_turn: false,
        folder: Some(PathBuf::from("/work")),
        repo_name: None,
        travels: true,
    }
}

fn run(branch: &str, uncommitted: u32, ahead: u32, upstream: Upstream) -> Vec<String> {
    commands(
        Path::new("/work"),
        &recent(Some(branch), uncommitted, ahead, upstream),
        false,
    )
}

#[test]
fn a_dirty_and_ahead_feature_branch_adds_commits_and_pushes() {
    assert_eq!(
        run("feat/x", 3, 2, Upstream::Set),
        vec![
            "git -C '/work' add -A",
            "git -C '/work' commit -m 'wip: relay'",
            "git -C '/work' push",
        ]
    );
}

#[test]
fn a_dirty_feature_branch_with_an_upstream_commits_and_pushes() {
    assert_eq!(
        run("feat/x", 1, 0, Upstream::Set),
        vec![
            "git -C '/work' add -A",
            "git -C '/work' commit -m 'wip: relay'",
            "git -C '/work' push",
        ]
    );
}

#[test]
fn an_ahead_only_feature_branch_just_pushes() {
    assert_eq!(
        run("feat/x", 0, 4, Upstream::Set),
        vec!["git -C '/work' push"]
    );
}

#[test]
fn no_upstream_or_a_gone_one_pushes_with_upstream() {
    for upstream in [Upstream::None, Upstream::Gone] {
        assert_eq!(
            run("feat/x", 0, 0, upstream),
            vec!["git -C '/work' push -u origin 'feat/x'"]
        );
        assert_eq!(
            run("feat/x", 2, 0, upstream),
            vec![
                "git -C '/work' add -A",
                "git -C '/work' commit -m 'wip: relay'",
                "git -C '/work' push -u origin 'feat/x'",
            ]
        );
    }
}

#[test]
fn a_clean_pushed_feature_branch_has_no_commands() {
    assert!(run("feat/x", 0, 0, Upstream::Set).is_empty());
}

#[test]
fn the_main_branch_only_gets_status_and_only_when_something_is_left() {
    let folder = Path::new("/work");
    let dirty = recent(Some("main"), 1, 0, Upstream::Set);
    assert_eq!(
        commands(folder, &dirty, true),
        vec!["git -C '/work' status"]
    );
    let ahead = recent(Some("main"), 0, 2, Upstream::Set);
    assert_eq!(commands(folder, &ahead, true).len(), 1);
    let none = recent(Some("main"), 0, 0, Upstream::None);
    assert_eq!(commands(folder, &none, true).len(), 1);
    let clean = recent(Some("main"), 0, 0, Upstream::Set);
    assert!(commands(folder, &clean, true).is_empty());
}

#[test]
fn no_branch_gets_status_when_something_is_left_and_nothing_when_clean() {
    let folder = Path::new("/work");
    let dirty = recent(None, 1, 0, Upstream::Set);
    assert_eq!(
        commands(folder, &dirty, false),
        vec!["git -C '/work' status"]
    );
    let clean = recent(None, 0, 0, Upstream::Set);
    assert!(commands(folder, &clean, false).is_empty());
}

#[test]
fn a_folder_with_a_quote_only_gets_git_status_when_something_is_left() {
    let folder = Path::new("/o'brien");
    let dirty = recent(Some("feat/x"), 2, 1, Upstream::None);
    assert_eq!(commands(folder, &dirty, false), vec!["git status"]);
    let clean = recent(Some("feat/x"), 0, 0, Upstream::Set);
    assert!(commands(folder, &clean, false).is_empty());
}

fn origin_head(root: &Path, head: &str) {
    let remotes = root.join(".git/refs/remotes/origin");
    std::fs::create_dir_all(&remotes).unwrap();
    std::fs::write(remotes.join("HEAD"), head).unwrap();
}

#[test]
fn the_default_branch_is_read_from_origin_head() {
    let room = tempfile::tempdir().unwrap();
    origin_head(room.path(), "ref: refs/remotes/origin/develop\n");
    assert_eq!(default_branch(room.path()).as_deref(), Some("develop"));
    assert!(on_main(room.path(), Some("develop")));
    assert!(!on_main(room.path(), Some("main")));
}

#[test]
fn without_origin_head_main_and_master_are_the_main_branches() {
    let room = tempfile::tempdir().unwrap();
    assert_eq!(default_branch(room.path()), None);
    assert!(on_main(room.path(), Some("main")));
    assert!(on_main(room.path(), Some("master")));
    assert!(!on_main(room.path(), Some("feat/x")));
    assert!(!on_main(room.path(), None));
}

#[test]
fn a_garbled_origin_head_is_ignored() {
    let room = tempfile::tempdir().unwrap();
    for said in [
        "abc123\n",
        "ref: refs/heads/main\n",
        "ref: refs/remotes/origin/a b\n",
    ] {
        origin_head(room.path(), said);
        assert_eq!(default_branch(room.path()), None, "{said}");
    }
}

#[test]
fn a_worktree_reads_the_origin_head_through_gitdir_and_commondir() {
    let room = tempfile::tempdir().unwrap();
    let main = room.path().join("main");
    origin_head(&main, "ref: refs/remotes/origin/trunk\n");
    let admin = main.join(".git/worktrees/wt");
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(admin.join("commondir"), "../..\n").unwrap();
    let tree = room.path().join("wt");
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();

    assert_eq!(default_branch(&tree).as_deref(), Some("trunk"));
    assert!(on_main(&tree, Some("trunk")));
}

#[test]
fn a_worktree_with_a_relative_gitdir_and_no_commondir_uses_its_own_admin_folder() {
    let room = tempfile::tempdir().unwrap();
    let tree = room.path().join("wt");
    let remotes = tree.join("admin/refs/remotes/origin");
    std::fs::create_dir_all(&remotes).unwrap();
    std::fs::write(remotes.join("HEAD"), "ref: refs/remotes/origin/dev\n").unwrap();
    std::fs::write(tree.join(".git"), "gitdir: admin\n").unwrap();

    assert_eq!(default_branch(&tree).as_deref(), Some("dev"));
}

fn in_folder(folder: &str, branch: Option<&str>, uncommitted: u32) -> Recent {
    let mut one = recent(branch, uncommitted, 0, Upstream::Set);
    one.folder = Some(PathBuf::from(folder));
    one
}

fn seen_at(mut one: Recent, second: i64) -> Recent {
    one.last = Timestamp::from_second(1_760_000_000 + second).unwrap();
    one
}

#[test]
fn lines_skip_other_computers_no_folder_clean_ones_and_repeated_folders() {
    let room = tempfile::tempdir().unwrap();
    let a = room.path().join("a").display().to_string();
    let b = room.path().join("b").display().to_string();
    let mut far = in_folder(&a, Some("feat/x"), 3);
    far.computer = Computer::Named("Studio".into());
    let mut nowhere = in_folder(&a, Some("feat/x"), 3);
    nowhere.folder = None;
    let records = [
        far,
        nowhere,
        seen_at(in_folder(&a, Some("feat/x"), 0), 40),
        seen_at(in_folder(&a, Some("feat/y"), 5), 10),
        seen_at(in_folder(&b, Some("feat/z"), 1), 20),
    ];

    let found = lines(&records);

    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].folder, b);
    assert_eq!(found[0].branch.as_deref(), Some("feat/z"));
    assert!(!found[0].main);
    assert_eq!(found[0].commands.len(), 3);
}

#[test]
fn a_folder_seen_twice_is_listed_once() {
    let room = tempfile::tempdir().unwrap();
    let a = room.path().display().to_string();
    let found = lines(&[
        seen_at(in_folder(&a, Some("feat/x"), 2), 20),
        seen_at(in_folder(&a, Some("feat/y"), 4), 10),
    ]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].branch.as_deref(), Some("feat/x"));
}

#[test]
fn the_newest_record_of_a_folder_wins_whatever_the_order_of_the_slice() {
    let room = tempfile::tempdir().unwrap();
    let a = room.path().display().to_string();
    let older_first = [
        seen_at(in_folder(&a, Some("feat/old"), 2), 10),
        seen_at(in_folder(&a, Some("feat/new"), 2), 90),
    ];
    let found = lines(&older_first);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].branch.as_deref(), Some("feat/new"));
    let newer_first = [older_first[1].clone(), older_first[0].clone()];
    assert_eq!(lines(&newer_first)[0].branch.as_deref(), Some("feat/new"));
}

#[test]
fn a_clean_newest_record_hides_an_older_dirty_one_of_the_same_folder() {
    let room = tempfile::tempdir().unwrap();
    let a = room.path().display().to_string();
    let found = lines(&[
        seen_at(in_folder(&a, Some("feat/old"), 5), 10),
        seen_at(in_folder(&a, Some("feat/new"), 0), 90),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_line_on_the_main_branch_is_marked_main_and_only_gets_status() {
    let room = tempfile::tempdir().unwrap();
    origin_head(room.path(), "ref: refs/remotes/origin/main\n");
    let folder = room.path().display().to_string();
    let found = lines(&[in_folder(&folder, Some("main"), 2)]);
    assert_eq!(found.len(), 1);
    assert!(found[0].main);
    assert_eq!(found[0].commands, vec![format!("git -C '{folder}' status")]);
}

#[test]
fn the_wire_form_of_a_line_is_camel_case() {
    let line = Line {
        folder: "/w".into(),
        branch: None,
        main: true,
        commands: vec!["x".into()],
    };
    let wire = serde_json::to_value(&line).unwrap();
    assert_eq!(wire["folder"], "/w");
    assert!(wire["branch"].is_null());
    assert_eq!(wire["main"], true);
    assert_eq!(wire["commands"][0], "x");
}
