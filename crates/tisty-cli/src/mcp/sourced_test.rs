use super::*;

fn page(source: &str) -> String {
    kept(source).0
}

#[test]
fn every_github_spelling_becomes_its_https_page() {
    for (said, want) in [
        (
            "git@github.com:acme/fastyaml/pull/419",
            "https://github.com/acme/fastyaml/pull/419",
        ),
        (
            "ssh://git@github.com/acme/fastyaml/pull/419",
            "https://github.com/acme/fastyaml/pull/419",
        ),
        (
            "https://api.github.com/repos/acme/fastyaml/pulls/419",
            "https://github.com/acme/fastyaml/pull/419",
        ),
        (
            "https://api.github.com/repos/acme/fastyaml/issues/7",
            "https://github.com/acme/fastyaml/issues/7",
        ),
        (
            "github.com/acme/fastyaml/issues/414",
            "https://github.com/acme/fastyaml/issues/414",
        ),
        (
            "http://github.com/acme/fastyaml/issues/414",
            "https://github.com/acme/fastyaml/issues/414",
        ),
        (
            "https://www.github.com/acme/fastyaml/issues/414",
            "https://github.com/acme/fastyaml/issues/414",
        ),
        (
            "acme/fastyaml#419",
            "https://github.com/acme/fastyaml/issues/419",
        ),
    ] {
        assert_eq!(page(said), want, "{said}");
    }
}

#[test]
fn tracking_and_secret_params_go_and_every_other_param_stays() {
    assert_eq!(
        page("https://github.com/acme/f/issues/1?notification_referrer_id=NT&utm_source=email&q=x"),
        "https://github.com/acme/f/issues/1?q=x"
    );
    assert_eq!(
        page("https://e.com/a?fbclid=1&gclid=2&ref_src=3&page=2"),
        "https://e.com/a?page=2"
    );
    assert_eq!(
        page("https://github.com/acme/x/issues/1?access_token=gho_FAKEFAKEFAKE1234567890abcdef"),
        "https://github.com/acme/x/issues/1"
    );
    assert_eq!(
        page("https://example.com/search?q=rust&page=2"),
        "https://example.com/search?q=rust&page=2"
    );
}

#[test]
fn what_is_not_github_is_left_as_it_came() {
    for said in [
        "q1w8yqde-0003#12",
        "sereno#1",
        "acme/fastyaml",
        "https://api.github.com/repos/a/b/commits/1",
    ] {
        assert_eq!(page(said), said, "{said}");
    }
}

#[test]
fn spellings_of_one_source_are_alike() {
    let want = alike("https://github.com/acme/fastyaml/pull/419");
    for said in [
        "git@github.com:acme/fastyaml/pull/419",
        "https://api.github.com/repos/acme/fastyaml/pulls/419?utm_source=x",
        "github.com/acme/fastyaml/pull/419#access_token=ghp_FAKEsecretTOKEN1234567890abcdefgh",
    ] {
        assert_eq!(alike(said), want, "{said}");
    }
    assert_eq!(alike("sereno#1"), alike("Sereno #1"));
    assert_eq!(alike("sereno#1"), alike("sereno: #1"));
}

#[test]
fn a_pull_and_an_issue_number_are_one_but_another_repo_or_number_is_not() {
    assert_eq!(
        one_number("https://github.com/acme/f/pull/5"),
        one_number("https://github.com/acme/f/issues/5")
    );
    assert_ne!(
        one_number("https://github.com/acme/f/pull/5"),
        one_number("https://github.com/acme/g/issues/5")
    );
    assert_ne!(
        one_number("https://github.com/acme/f/pull/5"),
        one_number("https://github.com/acme/f/issues/6")
    );
}

#[test]
fn a_weak_name_that_identifies_the_page_stays_in_the_source() {
    let sheet = "https://docs.google.com/spreadsheet/ccc?key=0AbcDEF";
    assert_eq!(kept(sheet), (sheet.to_string(), Vec::new()));
    assert_ne!(
        alike(sheet),
        alike("https://docs.google.com/spreadsheet/ccc?key=0XyzGHI")
    );
}

#[test]
fn a_name_before_the_host_goes_without_a_warning_and_a_password_with_one() {
    assert_eq!(
        kept("https://git@example.org/x"),
        ("https://example.org/x".to_string(), Vec::new())
    );
    let (page, dropped) = kept("https://me:Hunter2pass@example.org/x");
    assert_eq!(page, "https://example.org/x");
    assert_eq!(dropped, vec!["the password before the host of `source`"]);
}
