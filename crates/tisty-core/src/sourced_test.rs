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
fn a_page_with_a_password_or_a_key_is_none_and_one_with_a_weak_name_is_kept() {
    for said in [
        "https://docs.google.com/spreadsheet/ccc?key=0AbcDEF",
        "https://example.com/errors?code=200",
        "https://news.ycombinator.com/item?id=41234567",
        "https://www.youtube.com/watch?v=-kLm_3QzX7c&list=PLrAXtmErZgOeiKm4sgNOknGvNjby9efdf",
        "https://app.example.com/#/boards/7?card=12",
        "https://e.com/index.php?/auth/token/list?id=5",
        "https://e.com/login?next=https%3A%2F%2Fe.com%2Fhome%3Ftab%3D1",
        "https://e.com/auth/token/list",
        "https://e.com/docs/password-reset/how-to",
        "https://web.archive.org/web/2026/https://e.com/a?tab=1",
        "https://e.com/blog/sk-learn-user-guide-for-2026",
        "https://e.com/news/ASIA-Pacific-report-2026-edition",
        "https://e.com/a/npm_config_user_agent_in_scripts",
        "https://e.com/wiki/Caf%C3%A9_100%25_(bebida)",
        "https://e.com/commit/9fceb02d0ae598e95dc970b74767f19372d61af8",
        "https://www.notion.so/ana/Plan-1f2e3d4c5b6a79880112233445566778",
        "https://www.notion.so/ASIA-Pacific-report-1f2e3d4c5b6a79880112233445566778",
        "https://medium.com/@ana/sk-learn-pipelines-explained-9fceb02d0ae5",
        "https://conf.example.com/agenda?session=opening-keynote-and-welcome-2026",
        "https://acme.atlassian.net/browse/OPS-12?atlOrigin=eyJpIjoiNWRkNTljNzYxNjVmNDY3MDlhMDU5Y2ZhYzA5YTRkZjUiLCJwIjoiaiJ9",
        "https://app.powerbi.com/view?r=eyJrIjoiNWRkNTljNzYtMTY1Zi00NjcwLTlhMDUtOWNmYWMwOWE0ZGY1IiwidCI6IjEifQ",
        "https://e.com/x?to=https://b.example.com:8443/a@b",
    ] {
        assert_eq!(page(said).as_deref(), Some(said));
    }
    for said in [
        "https://app.example.com/invite?token=aaa",
        "https://me:Hunter2pass@example.org/x",
        "https://example.com/a?key=ghp_FAKEsecretTOKEN1234567890abcdefgh",
        "https://e.com/login?token=9fA2kLm83QzX&next=/home?tab=1",
        "https://e.com/a?password=Hunter2?Xy9Zsecret&tab=1",
        "https://e.com/a?next=/home?password=Hunter2?Xy9Zsecret&id=7",
        "https://app.example.com/cb#access_token=Abc123XyZ987&state=/home?tab=1",
        "https://app.example.com/#/callback?x=1#access_token=Abc123XyZ987",
        "https://e.com/x?auth=/login?token=Abc123XyZ987",
        "https://e.com/x?token=Abc123XyZ987?next=${HOST}",
        "https://e.com/x?a=1&amp;token=Abc123XyZ987",
        "https://e.com/login?next=https%3A%2F%2Fe.com%2Fcb%3Ftoken%3DAbc123XyZ987",
        "https://e.com/login?next=https%253A%252F%252Fe.com%253Ftoken%253DAbc123XyZ987",
        "https://app.example.com/x?session=9fA2kLm83QzXc71VbN40pTrY",
        "https://app.example.com/back?code=4fA2kLm83QzXc71VbN40pTrYw",
        "https://e.com/redirect/https%3A%2F%2Fe.com%2Fcb%3Ftoken%3DAbc123XyZ987",
        "https://e.com/reset;token=Abc123XyZ987",
        "https://e.com/reset/token=Abc123XyZ987",
        "https://e.com/search?q=ghp_FAKEsecretTOKEN1234567890abcdefgh",
        "https://e.com/ghp_FAKEsecretTOKEN1234567890abcdefgh",
        "https://e.com/x?to=%2Fghp_FAKEsecretTOKEN1234567890abcdefgh",
        "https://e.com/login?next=https://ana:Hunter2pass@example.org/x",
        "https://e.com/login?next=https%3A%2F%2Fana%3AHunter2pass%40example.org%2Fx",
        "https://hooks.slack.com/services/T000/B000/FAKEfake1234",
        "https://e.com/x?to=https://hooks.slack.com/services/T000/B000/FAKEfake1234",
        "HTTPS://hooks.slack.com/services/T000/B000/FAKEfake1234",
        "https://Hooks.Slack.com/services/T000/B000/FAKEfake1234",
        "https://ana@hooks.slack.com/services/T000/B000/FAKEfake1234",
        "https://e.com/x?to=HTTPS://ana@Hooks.Slack.com/services/T000/B000/FAKEfake1234",
        "https://e.com/login?next=https://ana:hunter2@example.org/x",
        "https://e.com/login?next=https://ana:correcthorsebattery@example.org/x",
        "https://e.com/login?next=https%3A%2F%2Fana%3Ahunter2%40example.org%2Fx",
        "https://e.com/x?key=prod-api-9fceb02d0ae598e95dc970b74767f193",
        "https://e.com/x?session=9fceb02d-0ae5-98e9-5dc9-70b74767f193",
    ] {
        assert_eq!(page(said), None, "{said}");
    }
}

#[test]
fn an_id_at_the_end_of_a_key_does_not_make_it_a_title() {
    let id = "9fceb02d0ae598e95dc970b74767f193";
    for (start, rest) in [
        ("sk-", id.to_string()),
        ("sk-proj-", id.to_string()),
        ("sk-or-v1-", id.repeat(2)),
    ] {
        assert_eq!(page(&format!("https://e.com/a/{start}{rest}")), None);
    }
}

#[test]
fn what_an_older_version_kept_still_names_its_page_and_only_a_place_or_tracking_is_set_apart() {
    for (one, same) in [
        (
            "https://app.example.com/#/a?",
            "https://app.example.com/#/a?utm_source=mail",
        ),
        (
            "https://e.com/#?tab=2",
            "https://e.com/#?tab=2&utm_source=mail",
        ),
        ("https://e.com/x", "https://e.com/x#Echobox=1700000001"),
        ("https://e.com/x#xtor=RSS-1", "https://e.com/x/#install"),
        (
            "https://e.com/s#gid=1",
            "https://e.com/s#gid=1:~:text=Total",
        ),
        ("https://e.com/s#gid=1", "https://e.com/s#gid=1&range=A1:B2"),
        ("https://e.com/d/edit", "https://e.com/d/edit#heading=h.abc"),
        ("https://e.com/a.pdf#page=2", "https://e.com/a.pdf#page=4"),
        ("https://e.com/watch?v=aB", "https://e.com/watch?v=aB#t=30s"),
    ] {
        assert_eq!(alike(one), alike(same));
    }
    for (one, other) in [
        (
            "https://e.com/s#gid=1:~:text=Total",
            "https://e.com/s#gid=2:~:text=Total",
        ),
        ("https://app.example.com/#/a", "https://app.example.com/#/b"),
        ("https://app.example.com/#!a", "https://app.example.com/#!b"),
    ] {
        assert_ne!(alike(one), alike(other));
    }
}

#[test]
fn what_tracks_goes_also_ahead_of_a_question_mark_in_a_value_and_a_route_stays_whole() {
    for (said, want) in [
        (
            "https://e.com/faq?utm_source=mail&q=why?",
            "https://e.com/faq?q=why?",
        ),
        (
            "https://e.com/faq?a=1&utm_source=mail&next=/home?tab=1#top",
            "https://e.com/faq?a=1&next=/home?tab=1#top",
        ),
        (
            "https://e.com/faq?q=why?&utm_source=mail",
            "https://e.com/faq?q=why?",
        ),
    ] {
        assert_eq!(page(said).as_deref(), Some(want));
        assert_eq!(alike(said), alike(want));
    }
    for whole in [
        "https://e.com/index.php?/auth/token/list?id=5",
        "https://e.com/index.php?/a=1&utm_source=mail&b=2?id=5",
        "https://e.com/x?utm_source=mail?id=5",
    ] {
        assert_eq!(page(whole).as_deref(), Some(whole));
    }
}

#[test]
fn the_forges_tell_no_case_apart_and_a_page_of_another_site_does() {
    for host in ["github.com", "gitlab.com", "bitbucket.org"] {
        assert_eq!(
            alike(&format!("https://{host}/Acme/App/issues/7")),
            alike(&format!("https://{host}/acme/app/issues/7")),
            "{host}"
        );
    }
    assert_ne!(
        alike("https://www.youtube.com/watch?v=aBcDeFgHiJk"),
        alike("https://www.youtube.com/watch?v=AbCdEfGhIjK")
    );
}

#[test]
fn a_token_in_three_parts_is_a_key_under_any_name_and_one_part_only_under_its_own() {
    let part = format!("ey{}", "JpIjoiNWRkNTljNzYx");
    let whole = [part.as_str(), part.as_str(), "FAKEfake1234567890"].join(".");
    assert_eq!(page(&format!("https://e.com/x?r={whole}")), None);
    assert_eq!(page(&format!("https://e.com/a/{whole}")), None);
    assert_eq!(page(&format!("https://e.com/x?token={part}")), None);
    assert!(page(&format!("https://e.com/x?r={part}")).is_some());
}

#[test]
fn capitals_here_and_there_are_no_title_neither_in_a_weak_name_nor_after_the_start_of_a_key() {
    let mixed = ["QwErTyUiOpAsDf", "GhJkLzXcVbNm"].join("-");
    assert_eq!(page(&format!("https://e.com/x?session={mixed}")), None);
    assert_eq!(page(&format!("https://e.com/a/sk-{mixed}")), None);
    for titled in [
        "https://e.com/x?session=Opening-Keynote-and-WELCOME-2026",
        "https://e.com/a/sk-Learning-pipelines-EXPLAINED-2026",
    ] {
        assert_eq!(page(titled).as_deref(), Some(titled));
    }
}
