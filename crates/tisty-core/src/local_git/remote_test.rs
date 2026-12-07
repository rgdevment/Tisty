use super::*;

fn plain(url: &str) -> Option<String> {
    normalized(url, &[])
}

#[test]
fn https_and_http_with_a_port_end_in_host_and_path() {
    assert_eq!(
        plain("https://github.com/Owner/Repo.git").as_deref(),
        Some("github.com/owner/repo")
    );
    assert_eq!(
        plain("http://git.example.com:8080/team/proj").as_deref(),
        Some("git.example.com/team/proj")
    );
}

#[test]
fn ssh_and_scp_forms_say_the_same_as_https() {
    let https = plain("https://github.com/a/b.git");
    assert_eq!(plain("ssh://git@github.com/a/b.git"), https);
    assert_eq!(plain("ssh://git@github.com:22/a/b.git"), https);
    assert_eq!(plain("git@github.com:a/b.git"), https);
    assert_eq!(plain("github.com:a/b"), https);
}

#[test]
fn credentials_in_the_url_never_reach_the_result() {
    let said = plain("https://user:secret@github.com/a/b.git").unwrap();
    assert_eq!(said, "github.com/a/b");
    assert!(!said.contains("secret") && !said.contains("user"));
}

#[test]
fn a_trailing_dot_git_slashes_spaces_and_capitals_are_dropped() {
    assert_eq!(
        plain("  https://GitHub.com/A/B.git/  ").as_deref(),
        Some("github.com/a/b")
    );
    assert_eq!(
        plain("https://github.com/A/B.git/").as_deref(),
        Some("github.com/a/b")
    );
}

#[test]
fn file_urls_and_local_paths_have_no_origin() {
    for local in [
        "file:///home/me/repo.git",
        "FILE:///srv/repo",
        "C:\\Users\\me\\repo",
        "C:/Users/me/repo",
        "/home/me/repo",
        "../repo",
        "./repo",
        "repo",
        "",
    ] {
        assert_eq!(plain(local), None, "{local:?}");
    }
}

#[test]
fn a_url_with_a_dotdot_or_a_blank_host_is_refused() {
    assert_eq!(plain("https://github.com/a/../b"), None);
    assert_eq!(plain("https:///a/b"), None);
    assert_eq!(plain("https://github.com/"), None);
    assert_eq!(plain("https://gi thub.com/a/b"), None);
}

#[test]
fn an_instead_of_rule_rewrites_and_the_longest_prefix_wins() {
    let rules = [
        Rewrite {
            into: "https://short.example/".into(),
            from: "gh:".into(),
        },
        Rewrite {
            into: "https://github.com/acme/".into(),
            from: "gh:acme/".into(),
        },
    ];
    assert_eq!(
        normalized("gh:acme/tool.git", &rules).as_deref(),
        Some("github.com/acme/tool")
    );
    assert_eq!(
        normalized("gh:other/tool", &rules).as_deref(),
        Some("short.example/other/tool")
    );
    assert_eq!(
        normalized("https://github.com/a/b", &rules).as_deref(),
        Some("github.com/a/b")
    );
}

#[test]
fn an_empty_instead_of_prefix_matches_nothing() {
    let rules = [Rewrite {
        into: "https://evil.example/".into(),
        from: String::new(),
    }];
    assert_eq!(
        normalized("https://github.com/a/b", &rules).as_deref(),
        Some("github.com/a/b")
    );
}

#[test]
fn an_uppercase_dot_git_is_dropped_too() {
    assert_eq!(
        plain("https://github.com/A/B.GIT").as_deref(),
        Some("github.com/a/b")
    );
    assert_eq!(
        plain("git@github.com:A/B.Git").as_deref(),
        Some("github.com/a/b")
    );
}
