use super::*;

fn cleaned(source: &str) -> String {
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
        assert_eq!(cleaned(said), want, "{said}");
    }
}

#[test]
fn tracking_and_secret_params_go_and_every_other_param_stays() {
    assert_eq!(
        cleaned(
            "https://github.com/acme/f/issues/1?notification_referrer_id=NT&utm_source=email&q=x"
        ),
        "https://github.com/acme/f/issues/1?q=x"
    );
    assert_eq!(
        cleaned("https://e.com/a?fbclid=1&gclid=2&ref_src=3&page=2"),
        "https://e.com/a?page=2"
    );
    assert_eq!(
        cleaned("https://github.com/acme/x/issues/1?access_token=gho_FAKEFAKEFAKE1234567890abcdef"),
        "https://github.com/acme/x/issues/1"
    );
    assert_eq!(
        cleaned("https://example.com/search?q=rust&page=2"),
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
        assert_eq!(cleaned(said), said, "{said}");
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

#[test]
fn a_page_differs_from_another_by_one_letter_past_its_host_and_not_on_github() {
    assert_ne!(
        alike("https://youtu.be/abcDEF12345"),
        alike("https://youtu.be/ABCdef12345")
    );
    assert_ne!(
        alike("https://example.com/?v=aB"),
        alike("https://example.com/?v=Ab")
    );
    assert_eq!(
        alike("HTTPS://Example.com/Notes/"),
        alike("https://example.com/Notes")
    );
    assert_eq!(
        alike("https://github.com/Acme/F/pull/5"),
        alike("https://github.com/acme/f/pull/5")
    );
}

#[test]
fn a_page_is_kept_only_when_all_that_follows_its_address_could_hold_no_key() {
    for said in [
        "https://docs.google.com/spreadsheet/ccc?key=0AbcDEF",
        "https://example.com/errors?code=200",
        "https://news.ycombinator.com/item?id=41234567",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42",
        "https://bugs.example.org/show_bug.cgi?id=1890123",
        "https://chat.example.com/?message=1234567890123456789",
        "https://app.example.com/#/boards/7?card=12",
    ] {
        assert_eq!(page(said).as_deref(), Some(said));
    }
    for said in [
        "https://app.example.com/invite?token=aaa",
        "https://me:Hunter2pass@example.org/x",
        "https://example.com/a?key=ghp_FAKEsecretTOKEN1234567890abcdefgh",
        "https://app.example.com/x?session=9fA2kLm83QzXc71VbN40pTrY",
        "https://app.example.com/back?code=4fA2kLm83QzXc71VbN40pTrYw",
        "https://app.example.com/x?anything=9fA2kLm83QzXc71VbN40pTrY",
        "https://app.example.com/x?9fA2kLm83QzXc71VbN40pTrY",
        "https://app.example.com/x?9fA2kLm83QzXc71VbN40pTrY=1",
        "https://app.example.com/#/open?s=9fA2kLm83QzXc71VbN40pTrY",
        "https://example.com/?q=is%3Aopen",
        "https://example.com/#access_token=9fA2kLm83QzXc71VbN40pTrY",
    ] {
        assert_eq!(page(said), None, "{said}");
    }
    assert_eq!(
        page("https://example.com/guide?utm_source=mail#Install").as_deref(),
        Some("https://example.com/guide")
    );
}
