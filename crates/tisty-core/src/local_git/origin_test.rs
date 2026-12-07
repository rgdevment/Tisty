use super::*;

fn repo(config: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(dir.path().join(".git").join("config"), config).unwrap();
    dir
}

#[test]
fn the_origin_url_of_the_repo_config_is_normalized() {
    let dir = repo(
        "[core]\n\tbare = false\n[remote \"origin\"]\n\turl = git@github.com:Acme/Tool.git\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n",
    );
    assert_eq!(of(dir.path()).as_deref(), Some("github.com/acme/tool"));
}

#[test]
fn another_remote_is_not_the_origin() {
    let dir = repo("[remote \"upstream\"]\n\turl = https://github.com/a/b\n");
    assert_eq!(of(dir.path()), None);
}

#[test]
fn a_repo_without_a_config_or_with_a_local_origin_has_none() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    assert_eq!(of(dir.path()), None);
    let local = repo("[remote \"origin\"]\n\turl = C:\repos\tool.git\n");
    assert_eq!(of(local.path()), None);
    let file = repo("[remote \"origin\"]\n\turl = file:///srv/tool.git\n");
    assert_eq!(of(file.path()), None);
}

#[test]
fn an_instead_of_in_the_repo_config_rewrites_the_url() {
    let dir = repo(
        "[remote \"origin\"]\n\turl = gh:tool.git\n[url \"https://github.com/acme/\"]\n\tinsteadOf = gh:\n",
    );
    assert_eq!(of(dir.path()).as_deref(), Some("github.com/acme/tool"));
}

#[test]
fn entries_read_sections_keys_and_quotes_and_skip_comments() {
    let said = "# a comment\n; another\n[Remote \"origin\"]\n  URL = \"https://x.example/a/b\"\n\n[url \"https://h/\"]\ninsteadOf=gh:\n";
    let found = entries(said);
    assert!(found.contains(&(
        "remote \"origin\"".to_string(),
        "url".to_string(),
        "https://x.example/a/b".to_string()
    )));
    assert_eq!(rewrites_in(said).len(), 1);
    assert_eq!(rewrites_in(said)[0].from, "gh:");
}
