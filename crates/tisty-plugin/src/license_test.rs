use super::*;

const GNU_THREE: [&str; 3] = ["LGPL-3.0", "GPL-3.0", "AGPL-3.0"];

#[test]
fn every_listed_license_fits() {
    for one in LICENSES {
        assert!(fits(one), "{one}");
        assert_eq!(read((*one).to_owned()), Ok((*one).to_owned()), "{one}");
    }
}

#[test]
fn the_ending_only_and_or_later_fit_the_three_gnu_ones() {
    for bare in GNU_THREE {
        for ending in ["-only", "-or-later"] {
            let said = format!("{bare}{ending}");
            assert!(fits(&said), "{said}");
        }
    }
}

#[test]
fn the_endings_do_not_fit_any_other_license() {
    for bare in LICENSES.iter().filter(|one| !GNU_THREE.contains(one)) {
        for ending in ["-only", "-or-later"] {
            let said = format!("{bare}{ending}");
            assert!(!fits(&said), "{said}");
        }
    }
}

#[test]
fn the_ai_reciprocity_terms_go_with_the_licenses_they_were_written_for_alone() {
    for bare in ["MIT", "ISC", "BSD-2-Clause", "BSD-3-Clause"] {
        assert!(fits(&format!("{bare} AND LicenseRef-ART-1.0")), "{bare}");
    }
    for said in [
        "Apache-2.0 AND LicenseRef-ART-1.0",
        "AGPL-3.0-only AND LicenseRef-ART-1.0",
        "LicenseRef-ART-1.0",
        "LicenseRef-ART-1.0 AND MIT",
        "MIT AND LicenseRef-ART-2.0",
        "MIT OR LicenseRef-ART-1.0",
    ] {
        assert!(!fits(said), "{said}");
    }
}

#[test]
fn a_license_that_does_not_fit_is_refused_as_said() {
    for said in [
        "0BSD",
        "Zlib",
        "Unlicense",
        "CC0-1.0",
        "GPL-2.0-only",
        "GPL-2.0",
        "MIT OR Apache-2.0",
        "mit",
        "MIT-only",
        "AGPL-3.0-",
        "AGPL-3.0-only-or-later",
    ] {
        assert!(!fits(said), "{said:?}");
        assert_eq!(
            read(said.to_owned()),
            Err(Refusal::BadLicense(said.to_owned())),
            "{said:?}"
        );
    }
}

#[test]
fn a_license_too_long_or_not_plain_is_refused_without_repeating_it() {
    for said in ["", " MIT", "MIT ", "MIT\u{202e}", &"x".repeat(61)] {
        assert_eq!(
            read(said.to_owned()),
            Err(Refusal::BadField("license")),
            "{said:?}"
        );
    }
}

#[test]
fn every_name_spelled_out_is_one_it_takes_and_none_is_said_twice() {
    let named = all();

    assert!(named.iter().all(|one| fits(one)), "{named:?}");
    assert!(named.contains(&"AGPL-3.0-only".to_owned()));
    assert_eq!(
        named.len(),
        named
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    );
}
