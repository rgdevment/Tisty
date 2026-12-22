use super::*;

#[test]
fn what_tisty_does_not_serve_yet_is_said_apart_and_never_granted() {
    let (_folder, judged) = judged_listed(&[perm("store.own", true), perm("share.folio", false)]);
    let cache = tempfile::tempdir().unwrap();

    let card = serde_json::to_value(card_of(&judged.admission)).unwrap();
    assert_eq!(card["waiting"][0]["id"], "share.folio");
    assert_eq!(card["optional"].as_array().unwrap().len(), 0);
    assert_eq!(card["withheld"].as_array().unwrap().len(), 0);
    let marked = Marked {
        taken: vec![key_of("share.folio", &Reach::Everything)],
        ..Marked::default()
    };
    let (state, _, _) = world();
    let refusal = chosen_record(&judged, &marked, true, cache.path(), &state).unwrap_err();
    assert_eq!(refusal.code, "notOffered");

    let folder = loose(&[perm("share.folio", true)]);
    let package = Package::from_contents(read_folder(folder.path()).unwrap().unwrap()).unwrap();
    let why = admit(&package, Provenance::Listed).unwrap_err();
    assert_eq!(said(&refused(&why))["code"], "notYet");
    assert_eq!(said(&refused(&why))["about"], "share.folio");
}

#[test]
fn a_record_from_before_lets_go_of_what_is_not_served_and_keeps_the_rest() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(records_at(cache.path())).unwrap();
    let (_folder, judged) = judged_listed(&[perm("store.own", true), perm("share.folio", false)]);
    let mut record = chosen(&judged, "all", false, true, cache.path()).unwrap();
    record.granted.push(grant("share.folio", Reach::Everything));
    recorded(cache.path(), record.clone()).unwrap();

    let_go_unserved(cache.path());

    let kept = record_of(cache.path(), &record.id).unwrap();
    assert_eq!(granted_ids(&kept), ["store.own"]);
    assert_eq!(kept.declared, record.declared);
}
