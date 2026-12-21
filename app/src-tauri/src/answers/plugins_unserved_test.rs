use super::*;

#[test]
fn what_tisty_does_not_serve_yet_is_said_apart_and_never_granted() {
    let folder = loose(&[perm("store.own", true), perm("docs.write", false)]);
    let cache = tempfile::tempdir().unwrap();
    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["waiting"][0]["id"], "docs.write");
    assert_eq!(card["optional"].as_array().unwrap().len(), 0);
    assert_eq!(card["withheld"].as_array().unwrap().len(), 0);
    let marked = Marked {
        taken: vec![key_of("docs.write", &Reach::Everything)],
        ..Marked::default()
    };
    let (state, _, _) = world();
    let refusal = chosen_record(&judged.unwrap(), &marked, true, cache.path(), &state).unwrap_err();
    assert_eq!(refusal.code, "notOffered");

    let folder = loose(&[perm("docs.write", true)]);
    let (looked, judged) = looked_at(folder.path(), true, cache.path());
    assert_eq!(said(&looked)["code"], "notYet");
    assert_eq!(said(&looked)["about"], "docs.write");
    assert!(judged.is_none());
}

#[test]
fn a_record_from_before_lets_go_of_what_is_not_served_and_keeps_the_rest() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(records_at(cache.path())).unwrap();
    let (_folder, judged) = judged_loose(&[perm("store.own", true), perm("docs.write", false)]);
    let mut record = chosen(&judged, "all", false, true, cache.path()).unwrap();
    record.granted.push(grant("docs.write", Reach::Everything));
    recorded(cache.path(), record.clone()).unwrap();

    let_go_unserved(cache.path());

    let kept = record_of(cache.path(), &record.id).unwrap();
    assert_eq!(granted_ids(&kept), ["store.own"]);
    assert_eq!(kept.declared, record.declared);
}
