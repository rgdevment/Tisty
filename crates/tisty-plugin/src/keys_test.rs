use super::*;
use crate::samples::{SAMPLES, UNTIL, list, sample};

#[test]
fn a_list_either_root_signed_opens() {
    assert_eq!(list("list").community.as_ref(), Some(&SAMPLES.community));
    assert_eq!(list("rotated").community.as_ref(), Some(&SAMPLES.next));
}

#[test]
fn a_list_no_root_signed_is_refused_whoever_it_names() {
    assert_eq!(
        opened(sample("not-a-root"), &SAMPLES.roots),
        Err(Fault::Unsigned)
    );
}

#[test]
fn a_list_an_ed25519_key_signed_is_refused_even_with_that_key_for_a_root() {
    let posing = Roots {
        main: SAMPLES.ed25519.clone(),
        ..SAMPLES.roots.clone()
    };

    for roots in [&SAMPLES.roots, &posing] {
        assert_eq!(opened(sample("list-ed25519"), roots), Err(Fault::Unsigned));
    }
}

#[test]
fn a_list_that_names_a_key_twice_or_one_of_another_kind_is_refused() {
    for name in ["naming-a-root", "naming-ed25519"] {
        assert_eq!(opened(sample(name), &SAMPLES.roots), Err(Fault::Muddled));
    }
    let muddled = |change: fn(&mut Keys)| {
        let mut keys = list("list");
        change(&mut keys);
        !well_formed(&keys, &SAMPLES.roots)
    };
    assert!(!muddled(|_| ()));
    assert!(muddled(
        |keys| keys.revoked = vec![SAMPLES.community.clone()]
    ));
    assert!(muddled(|keys| keys.revoked = vec![SAMPLES.ed25519.clone()]));
    assert!(muddled(|keys| {
        keys.revoked = vec![SAMPLES.next.clone(), SAMPLES.next.clone()];
    }));
    assert!(muddled(|keys| {
        keys.community = Some(SAMPLES.roots.spare.clone());
    }));
    assert!(muddled(|keys| keys.community = Some(Key::new("U0"))));
}

#[test]
fn a_field_of_a_later_list_is_let_by_and_opens_nothing() {
    let later = list("later");

    assert_eq!(later.serial, 4);
    assert_eq!(later.community.as_ref(), Some(&SAMPLES.community));
}

#[test]
fn a_list_only_moves_ahead() {
    let (first, rotated) = (list("list"), list("rotated"));
    let took = |held: Option<&Keys>, name| newer(held, sample(name), &SAMPLES.roots).unwrap();

    assert_eq!(took(None, "list").as_ref(), Some(&first));
    assert_eq!(took(Some(&first), "rotated").as_ref(), Some(&rotated));
    assert_eq!(took(Some(&rotated), "list"), None);
    assert_eq!(took(Some(&first), "another-first"), None);
}

#[test]
fn a_list_too_long_for_the_feed_is_not_looked_at() {
    let mut long = sample("list").clone();
    long.body.push_str(&" ".repeat(LIST_AT_MOST));

    assert_eq!(opened(&long, &SAMPLES.roots), Err(Fault::Unreadable));
}

#[test]
fn the_communitys_key_ends_with_the_list() {
    let keys = list("list");

    assert_eq!(keys.for_community(UNTIL), Ok(&SAMPLES.community));
    assert_eq!(keys.for_community(UNTIL + 1), Err(NoKey::Expired));
    let none = Keys {
        community: None,
        ..keys
    };
    assert_eq!(none.for_community(1), Err(NoKey::None));
}

#[test]
fn a_revoked_key_is_told_by_its_print() {
    let print = SAMPLES.community.print().unwrap();

    assert!(list("rotated").has_revoked(&print));
    assert!(!list("list").has_revoked(&print));
    assert!(!list("rotated").has_revoked(&SAMPLES.next.print().unwrap()));
}

fn naming(packages: &[&str]) -> Keys {
    Keys {
        packages: packages.iter().map(|one| (*one).to_owned()).collect(),
        ..list("list")
    }
}

#[test]
fn a_list_names_the_packages_taken_back_by_their_print_and_once_each() {
    let print = "a".repeat(64);

    assert!(well_formed(&naming(&[&print]), &SAMPLES.roots));
    for wrong in [
        vec![""],
        vec!["kanban-board"],
        vec![print.as_str(), print.as_str()],
    ] {
        assert!(!well_formed(&naming(&wrong), &SAMPLES.roots), "{wrong:?}");
    }
    assert!(naming(&[&print]).has_taken_back(&print));
    assert!(!naming(&[&print]).has_taken_back(&"b".repeat(64)));
}

#[test]
fn a_list_with_no_package_taken_back_reads_as_before_and_one_with_some_names_them() {
    let print = "a".repeat(64);
    let said = serde_json::to_value(naming(&[&print])).unwrap();

    assert!(list("list").packages.is_empty());
    assert!(
        serde_json::to_value(list("list"))
            .unwrap()
            .get("packages")
            .is_none()
    );
    assert_eq!(said["packages"], serde_json::json!([print]));
}

#[test]
fn sixteen_packages_taken_back_fit_in_a_list_beside_a_revoked_key() {
    let prints: Vec<String> = (0..16).map(|n| format!("{n:064}")).collect();
    let keys = Keys {
        packages: prints,
        ..list("rotated")
    };
    let list = Sealed {
        body: to_sign(&SAMPLES.roots.spare, &keys).unwrap(),
        signature: sample("rotated").signature.clone(),
    };

    let weight = serde_json::to_string(&list).unwrap().len();
    assert!(weight <= LIST_AT_MOST, "{weight}");
}
