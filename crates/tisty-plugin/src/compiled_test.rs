use super::*;
use crate::samples::{SAMPLES, package, seal};
use crate::trust::{SealFault, Trust, vouched};
use crate::{RESERVED_IDS, Refusal, keys};

#[test]
fn what_is_compiled_in_reads_and_holds_together() {
    let roots: Option<Roots> = serde_json::from_str(ROOTS).unwrap();
    let list: Option<Sealed> = serde_json::from_str(LIST).unwrap();

    match (roots, list) {
        (None, None) => assert!(super::roots().is_none() && super::list().is_none()),
        (Some(roots), Some(list)) => {
            let keys = keys::opened(&list, &roots).expect("no root signed it");
            assert!(keys.for_community(0).is_ok(), "it names no community key");
            let weight = serde_json::to_vec(&list).unwrap().len();
            assert!(weight <= keys::LIST_AT_MOST, "the feed has no room for it");
        }
        _ => panic!("the roots and the list go in together"),
    }
}

#[test]
fn no_key_of_the_samples_is_ever_compiled_in() {
    for key in [
        &SAMPLES.roots.main,
        &SAMPLES.roots.spare,
        &SAMPLES.community,
        &SAMPLES.next,
        &SAMPLES.officials,
    ] {
        let key = serde_json::to_string(key).unwrap();
        assert!(!ROOTS.contains(&key) && !LIST.contains(key.trim_matches('"')));
    }
}

#[test]
fn with_the_keys_compiled_in_no_seal_makes_a_plugin_one_of_tistys_own() {
    let keys = super::list()
        .zip(super::roots())
        .map(|(list, roots)| keys::opened(list, roots).unwrap());
    let trust = Trust {
        keys: keys.as_ref(),
        now: 0,
    };

    for id in RESERVED_IDS.iter().copied().chain(["tisty-notes"]) {
        assert_eq!(
            vouched(&package(id, "1.0.0", b"x"), Some(&seal("posing")), trust),
            Err(Refusal::Seal(SealFault::Reserved)),
            "{id}"
        );
    }
}
