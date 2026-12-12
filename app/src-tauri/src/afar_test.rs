use super::*;

fn address(at: &str) -> reqwest::Url {
    reqwest::Url::parse(at).unwrap()
}

#[test]
fn a_redirect_into_this_machine_or_its_network_is_never_followed() {
    for inside in [
        "http://127.0.0.1:8080/",
        "http://10.0.0.1/",
        "http://10.255.3.4/",
        "http://192.168.1.1/",
        "http://192.168.200.7/",
        "http://169.254.169.254/latest",
        "http://[::1]/",
        "http://localhost/",
        "http://localhost:3000/",
    ] {
        assert!(!follows(0, &address(inside)), "{inside}");
    }
}

#[test]
fn a_redirect_to_a_public_address_is_followed_until_the_cap() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(follows(0, &address(outside)), "{outside}");
        assert!(follows(REDIRECTS - 1, &address(outside)), "{outside}");
    }
}

#[test]
fn a_redirect_past_the_cap_is_not_followed_even_to_a_public_address() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(!follows(REDIRECTS, &address(outside)), "{outside}");
        assert!(!follows(REDIRECTS + 1, &address(outside)), "{outside}");
        assert!(!follows(usize::MAX, &address(outside)), "{outside}");
    }
}

#[test]
fn an_address_that_only_wears_another_one_is_still_inside() {
    for inside in [
        "http://198.18.0.1/",
        "http://198.19.255.254/",
        "http://192.0.0.1/",
        "http://240.0.0.1/",
        "http://255.255.255.255/",
        "http://[fec0::1]/",
        "http://[64:ff9b::a00:1]/",
        "http://[2002:c0a8:101::1]/",
        "http://[::a00:1]/",
        "http://[::7f00:1]/",
        "http://[64:ff9b:1::1]/",
    ] {
        assert!(!reaches_outside(&address(inside)), "{inside}");
    }
}

#[test]
fn a_public_address_wearing_another_one_is_still_outside() {
    for outside in ["http://[64:ff9b::101:101]/", "http://[2002:101:101::1]/"] {
        assert!(reaches_outside(&address(outside)), "{outside}");
    }
}
