use serde_json::json;

use super::*;

#[test]
fn a_value_set_is_read_back_and_kept_through_its_file() {
    let mut own = Own::default();
    own.set("board", json!({"columns": ["todo", "done"]}))
        .unwrap();

    let again = Own::read(&own.written());

    assert_eq!(
        again.get("board").unwrap(),
        Some(&json!({"columns": ["todo", "done"]}))
    );
    assert_eq!(again.get("other").unwrap(), None);
    assert_eq!(again.keys(), vec!["board"]);
}

#[test]
fn a_key_is_a_short_name_with_no_control_characters() {
    let mut own = Own::default();
    for bad in ["", "a\nb", "tab\there", &"x".repeat(LONGEST_KEY + 1)] {
        assert_eq!(own.set(bad, json!(1)), Err(Kept::Invalid), "{bad:?}");
        assert_eq!(own.get(bad), Err(Kept::Invalid), "{bad:?}");
        assert_eq!(own.delete(bad), Err(Kept::Invalid), "{bad:?}");
    }
    for good in [
        "a",
        "../../etc/passwd",
        "CON",
        "ñandú 🙂",
        &"é".repeat(LONGEST_KEY),
    ] {
        assert_eq!(own.set(good, json!(1)), Ok(()), "{good:?}");
    }
    assert_eq!(own.keys().len(), 5);
}

#[test]
fn a_value_past_its_size_is_refused_and_nothing_changes() {
    let mut own = Own::default();
    own.set("kept", json!("before")).unwrap();

    let refused = own.set("kept", json!("x".repeat(LARGEST_VALUE)));

    assert_eq!(refused, Err(Kept::Invalid));
    assert_eq!(own.get("kept").unwrap(), Some(&json!("before")));
}

#[test]
fn a_store_past_its_size_says_full_and_keeps_what_it_had() {
    let mut own = Own::default();
    let big = json!("y".repeat(LARGEST_VALUE - 100));
    let mut kept = 0;
    let full = loop {
        match own.set(&format!("k{kept}"), big.clone()) {
            Ok(()) => kept += 1,
            Err(why) => break why,
        }
    };

    assert_eq!(full, Kept::Full);
    assert_eq!(own.keys().len(), kept);
    assert!(own.written().len() <= LARGEST_STORE);
    assert_eq!(own.get(&format!("k{kept}")).unwrap(), None);
}

#[test]
fn a_full_store_still_takes_a_smaller_value_in_place_of_a_bigger_one() {
    let mut own = Own::default();
    let big = json!("y".repeat(LARGEST_VALUE - 100));
    let mut kept = 0;
    while own.set(&format!("k{kept}"), big.clone()).is_ok() {
        kept += 1;
    }

    assert_eq!(own.set("k0", json!("small")), Ok(()));
    assert_eq!(own.set(&format!("k{kept}"), json!("fits now")), Ok(()));
}

#[test]
fn a_store_past_its_count_of_keys_says_full() {
    let mut own = Own::default();
    for i in 0..MOST_KEYS {
        own.set(&format!("k{i}"), json!(i)).unwrap();
    }

    assert_eq!(own.set("one more", json!(1)), Err(Kept::Full));
    assert_eq!(own.set("k0", json!("replaced")), Ok(()));
    assert_eq!(own.keys().len(), MOST_KEYS);
}

#[test]
fn deleting_says_whether_the_key_was_there() {
    let mut own = Own::default();
    own.set("gone", json!(true)).unwrap();

    assert_eq!(own.delete("gone"), Ok(true));
    assert_eq!(own.delete("gone"), Ok(false));
    assert!(own.keys().is_empty());
}

#[test]
fn a_file_that_does_not_read_starts_empty_and_bad_keys_are_dropped() {
    assert_eq!(Own::read(b"not json"), Own::default());
    assert_eq!(Own::read(b"[1,2]"), Own::default());
    let read = Own::read(br#"{"fine": 1, "": 2}"#);
    assert_eq!(read.keys(), vec!["fine"]);
}
