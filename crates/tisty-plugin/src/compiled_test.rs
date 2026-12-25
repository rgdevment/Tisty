use super::*;
use crate::samples::{SAMPLES, package, seal};
use crate::trust::{SealFault, Trust, vouched};
use crate::{RESERVED_IDS, Refusal, keys};

#[test]
fn the_list_compiled_in_is_signed_by_the_main_root_and_names_both_keys() {
    let roots: Roots = serde_json::from_str(ROOTS).unwrap();
    let list: Sealed = serde_json::from_str(LIST).unwrap();

    let by_main = Roots {
        spare: SAMPLES.roots.spare.clone(),
        ..roots.clone()
    };
    let keys = keys::opened(&list, &by_main).expect("the main root did not sign it");
    assert!(keys.community.is_some() && keys.officials.is_some());
    assert_eq!(keys::opened(&list, &roots), Ok(keys));
    let weight = serde_json::to_vec(&list).unwrap().len();
    assert!(weight <= keys::LIST_AT_MOST, "the feed has no room for it");
    assert_eq!(super::roots(), Some(&roots));
    assert_eq!(super::list(), Some(&list));
}

#[test]
fn no_key_of_the_samples_is_ever_compiled_in() {
    for key in [
        &SAMPLES.roots.main,
        &SAMPLES.roots.spare,
        &SAMPLES.community,
        &SAMPLES.next,
        &SAMPLES.officials,
        &SAMPLES.next_officials,
    ] {
        let key = serde_json::to_string(key).unwrap();
        assert!(!ROOTS.contains(&key) && !LIST.contains(key.trim_matches('"')));
    }
}

#[test]
fn with_the_keys_compiled_in_no_other_key_makes_a_plugin_one_of_tistys_own() {
    let keys = keys::opened(super::list().unwrap(), super::roots().unwrap()).unwrap();
    let trust = Trust {
        keys: Some(&keys),
        now: 0,
    };

    for id in RESERVED_IDS.iter().copied().chain(["tisty-notes"]) {
        assert_eq!(keys.key_of(id), keys.officials.as_ref(), "{id}");
        assert_ne!(keys.key_of(id), keys.community.as_ref(), "{id}");
        for by in ["posing", "own", "own-later"] {
            assert_eq!(
                vouched(&package(id, "1.0.0", b"x"), Some(&seal(by)), trust),
                Err(Refusal::Seal(SealFault::Broken)),
                "{id} by {by}"
            );
        }
    }
    assert_eq!(keys.key_of("kanban-board"), keys.community.as_ref());
}
