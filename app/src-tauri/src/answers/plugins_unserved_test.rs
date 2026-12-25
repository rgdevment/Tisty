use super::*;

#[test]
fn what_tisty_does_not_serve_yet_stops_the_plugin_that_asks_for_it_even_as_optional() {
    for required in [true, false] {
        let folder = loose(&[perm("store.own", true), perm("share.folio", required)]);
        let package = Package::from_contents(read_folder(folder.path()).unwrap().unwrap()).unwrap();

        let why = admit(&package, Provenance::Listed).unwrap_err();

        assert!(why.to_string().contains("share.folio"), "{why}");
        assert_eq!(said(&refused(&why))["code"], "notYet", "{required}");
        assert_eq!(said(&refused(&why))["about"], "share.folio", "{required}");
    }
}

#[test]
fn a_record_from_before_lets_go_of_what_is_not_served_and_keeps_the_rest() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(records_at(cache.path())).unwrap();
    let (_folder, judged) = judged_listed(&[perm("store.own", true)]);
    let mut record = chosen(&judged, "all", false, true, cache.path()).unwrap();
    record.granted.push(grant("share.folio", Reach::Everything));
    record
        .declared
        .push(grant("share.folio", Reach::Everything));
    recorded(cache.path(), record.clone()).unwrap();

    let_go_unserved(cache.path());

    let kept = record_of(cache.path(), &record.id).unwrap();
    assert_eq!(granted_ids(&kept), ["store.own"]);
    assert_eq!(kept.declared, record.declared);
}

#[test]
fn only_a_plugin_that_does_not_open_says_where_its_author_keeps_it() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(records_at(cache.path())).unwrap();
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let open = chosen(&judged, "all", false, true, cache.path()).unwrap();
    written(cache.path(), &open, &judged).unwrap();
    let old = Installed {
        api: "0.9.0".to_owned(),
        ..open.clone()
    };
    let told = |record: &Installed, backed: bool| {
        let row = row_of(
            cache.path(),
            record,
            true,
            &tisty_plugin::safe::Launches::default(),
            &tisty_plugin::health::Marks::default(),
            backed,
            &Locales::new(),
        );
        (row.why, row.repository)
    };
    let kept = tisty_plugin::manifest::repository(judged.package.manifest());

    assert!(kept.is_some());
    assert_eq!(told(&old, true), (Some("apiOther"), kept));
    assert_eq!(told(&open, true), (None, None));
    assert_eq!(told(&open, false), (Some("unbacked"), None));
}

#[test]
fn an_untouched_plugin_that_breaks_a_newer_rule_says_which_and_one_that_changed_is_not_vouched_for()
{
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(records_at(cache.path())).unwrap();
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let open = chosen(&judged, "all", false, true, cache.path()).unwrap();
    written(cache.path(), &open, &judged).unwrap();
    let folder = cache.path().join(PACKAGES).join(&open.id);
    let first = std::fs::read_to_string(folder.join("manifest.json")).unwrap();
    let approved_with = |more: &str| {
        let text = first.replacen('{', &format!("{{{more},"), 1);
        std::fs::write(folder.join("manifest.json"), text).unwrap();
        let laid = tisty_plugin::approved::laid(&folder).unwrap();
        let record = Installed {
            print: laid.print(),
            ..open.clone()
        };
        recorded(cache.path(), record.clone()).unwrap();
        record
    };
    let backs = backs_at(cache.path());
    let told = |record: Installed| {
        let (record, backed) = judged_now(cache.path(), record, &backs, |_| false).unwrap();
        let row = row_of(
            cache.path(),
            &record,
            true,
            &tisty_plugin::safe::Launches::default(),
            &tisty_plugin::health::Marks::default(),
            backed,
            &Locales::new(),
        );
        (row.standing, row.why, row.about, row.repository.is_some())
    };

    let about = |named: &str| Some(named.to_owned());
    for (named, why) in [("mermaid@13", "libraryLent"), ("mermaid@11", "library")] {
        let record = approved_with(&format!(r#""uses":["{named}"]"#));
        assert_eq!(told(record), ("disabled", Some(why), about(named), true));
    }
    let record = approved_with(r#""ends":"2.0.0""#);
    assert_eq!(told(record).1, Some("malformed"));

    let record = approved_with(r#""uses":["mermaid@13"]"#);
    std::fs::write(folder.join("more.js"), "1").unwrap();
    assert_eq!(told(record), ("disabled", Some("unbacked"), None, false));
}
