use super::*;
use std::path::PathBuf;

fn repo() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("main").join(".git")).unwrap();
    tmp
}

fn worktree(tmp: &Path, name: &str) -> PathBuf {
    let admin = tmp.join("main").join(".git").join("worktrees").join(name);
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(
        admin.join("commondir"),
        "../..
",
    )
    .unwrap();
    let at = tmp.join(name);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(
        at.join(".git"),
        format!(
            "gitdir: {}
",
            admin.display()
        ),
    )
    .unwrap();
    at
}

fn of_path(at: &Path) -> Places {
    of(&at.display().to_string())
}

#[test]
fn a_plain_repo_has_a_folder_and_a_project() {
    let tmp = repo();
    let places = of_path(&tmp.path().join("main"));

    let folder = places.folder.unwrap();
    let project = places.project.unwrap();
    assert!(folder.starts_with("folder-"), "{folder}");
    assert!(project.starts_with("project-"), "{project}");
    assert_eq!(folder.len(), "folder-".len() + 16);
    assert_eq!(project.len(), "project-".len() + 16);
}

#[test]
fn a_subfolder_maps_to_the_root_of_its_repo() {
    let tmp = repo();
    let deep = tmp.path().join("main").join("a").join("b");
    std::fs::create_dir_all(&deep).unwrap();

    assert_eq!(of_path(&deep), of_path(&tmp.path().join("main")));
}

#[test]
fn a_worktree_shares_the_project_of_its_main_and_not_the_folder() {
    let tmp = repo();
    let linked = worktree(tmp.path(), "wt1");
    let main = of_path(&tmp.path().join("main"));
    let other = of_path(&linked);

    assert_eq!(other.project, main.project);
    assert_ne!(other.folder, main.folder);
    assert!(other.folder.is_some());
}

#[test]
fn two_worktrees_share_the_project_and_differ_in_folder() {
    let tmp = repo();
    let one = of_path(&worktree(tmp.path(), "wt1"));
    let two = of_path(&worktree(tmp.path(), "wt2"));

    assert_eq!(one.project, two.project);
    assert_ne!(one.folder, two.folder);
}

#[test]
fn a_subfolder_of_a_worktree_maps_to_the_worktree() {
    let tmp = repo();
    let linked = worktree(tmp.path(), "wt1");
    let deep = linked.join("src").join("x");
    std::fs::create_dir_all(&deep).unwrap();

    assert_eq!(of_path(&deep), of_path(&linked));
}

#[test]
fn a_worktree_without_commondir_falls_back_to_its_own_git_dir() {
    let tmp = repo();
    let linked = worktree(tmp.path(), "wt1");
    let admin = tmp
        .path()
        .join("main")
        .join(".git")
        .join("worktrees")
        .join("wt1");
    std::fs::remove_file(admin.join("commondir")).unwrap();

    let main = of_path(&tmp.path().join("main"));
    let other = of_path(&linked);
    assert_ne!(other.project, main.project);
    assert!(other.project.is_some());
}

#[test]
fn two_separate_repos_have_different_folders_and_projects() {
    let tmp = repo();
    std::fs::create_dir_all(tmp.path().join("second").join(".git")).unwrap();

    let one = of_path(&tmp.path().join("main"));
    let two = of_path(&tmp.path().join("second"));
    assert_ne!(one.folder, two.folder);
    assert_ne!(one.project, two.project);
}

#[test]
fn the_same_place_gives_the_same_keys_and_a_trailing_slash_changes_nothing() {
    let tmp = repo();
    let at = tmp.path().join("main");

    assert_eq!(of_path(&at), of_path(&at));
    assert_eq!(of(&format!("{}/", at.display())), of_path(&at));
}

#[test]
fn no_git_up_the_tree_and_an_empty_cwd_give_the_default() {
    let tmp = tempfile::tempdir().unwrap();
    let plain = tmp.path().join("plain");
    std::fs::create_dir_all(&plain).unwrap();

    assert_eq!(of_path(&plain), Places::default());
    assert_eq!(of(""), Places::default());
    assert_eq!(of("   "), Places::default());
}
