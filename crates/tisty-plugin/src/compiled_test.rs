use super::*;
use crate::keys;
use crate::samples::SAMPLES;

#[test]
fn what_is_compiled_in_reads_and_holds_together() {
    let roots: Option<Roots> = serde_json::from_str(ROOTS).unwrap();
    let list: Option<Sealed> = serde_json::from_str(LIST).unwrap();

    match (roots, list) {
        (None, None) => assert!(super::roots().is_none() && super::list().is_none()),
        (Some(roots), Some(list)) => {
            assert!(keys::opened(&list, &roots).is_ok(), "no root signed it");
            let weight = serde_json::to_vec(&list).unwrap().len();
            assert!(weight <= keys::LIST_AT_MOST, "the feed has no room for it");
        }
        _ => panic!("the roots and the list go in together"),
    }
}

#[test]
fn no_key_of_the_samples_is_ever_compiled_in() {
    for key in [&SAMPLES.roots.main, &SAMPLES.community, &SAMPLES.next] {
        let key = serde_json::to_string(key).unwrap();
        assert!(!ROOTS.contains(&key) && !LIST.contains(key.trim_matches('"')));
    }
}
