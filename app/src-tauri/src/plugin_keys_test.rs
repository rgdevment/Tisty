use super::*;
use crate::plugin_samples::{Samples, samples};

impl Samples {
    fn serial(&self, home: &Path) -> Option<u64> {
        Keyring::with(home, Some(&self.roots), Some(&self.signed["list"]), 1)
            .keys
            .map(|one| one.serial)
    }
}

#[test]
fn a_newer_list_kept_here_takes_the_place_of_the_one_compiled_in() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let mut keyring = Keyring::with(home.path(), Some(&samples.roots), None, 1);

    keyring
        .take(
            home.path(),
            samples.list("rotated"),
            &samples.signed["rotated"],
        )
        .unwrap();

    assert_eq!(samples.serial(home.path()), Some(2));
}

#[test]
fn a_kept_list_nobody_signed_or_that_is_no_newer_is_passed_over() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    for name in [
        "not-a-root",
        "naming-ed25519",
        "list-ed25519",
        "another-first",
        "listed",
    ] {
        write(home.path(), LIST, &samples.signed[name]).unwrap();

        assert_eq!(samples.serial(home.path()), Some(1), "{name}");
    }
    std::fs::write(home.path().join(LIST), b"{").unwrap();
    assert_eq!(samples.serial(home.path()), Some(1));
}

#[test]
fn the_window_starts_with_the_keys_compiled_in() {
    let home = tempfile::tempdir().unwrap();
    let built = compiled::list()
        .zip(compiled::roots())
        .map(|(list, roots)| keys::opened(list, roots).unwrap());

    let keyring = Keyring::at(home.path());

    assert_eq!(keyring.has_roots(), built.is_some());
    assert_eq!(keyring.trust().keys, built.as_ref());
}

#[test]
fn with_no_root_nothing_kept_is_believed() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    write(home.path(), LIST, &samples.signed["list"]).unwrap();

    let keyring = Keyring::with(home.path(), None, None, 1);

    assert!(!keyring.has_roots());
    assert!(keyring.trust().keys.is_none());
}

#[test]
fn a_list_kept_meanwhile_is_never_replaced_by_an_older_one() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let loaded = || Keyring::with(home.path(), Some(&samples.roots), None, 1);
    let (mut slow, mut quick) = (loaded(), loaded());
    let list = |name: &str| (samples.list(name), &samples.signed[name]);

    let (keys, sealed) = list("rotated");
    quick.take(home.path(), keys, sealed).unwrap();
    let (keys, sealed) = list("list");
    slow.take(home.path(), keys, sealed).unwrap();

    assert_eq!(samples.serial(home.path()), Some(2));
    assert_eq!(slow.keys.unwrap().serial, 2);
}

fn feed(list: &serde_json::Value) -> String {
    serde_json::json!({ "schema": 1, "latest": "1.61.0", "pluginKeys": list }).to_string()
}

#[test]
fn a_newer_list_in_the_release_feed_is_kept_and_an_older_one_is_not() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let take = |name: &str| {
        let said = feed(&serde_json::to_value(&samples.signed[name]).unwrap());
        let mut keyring = Keyring::with(
            home.path(),
            Some(&samples.roots),
            Some(&samples.signed["list"]),
            1,
        );
        taken_from(home.path(), &said, &mut keyring)
    };

    assert!(take("rotated"));
    assert_eq!(samples.serial(home.path()), Some(2));
    for refused in ["rotated", "list", "another-first", "not-a-root", "listed"] {
        assert!(!take(refused), "{refused}");
    }
    assert_eq!(samples.serial(home.path()), Some(2));
}

#[test]
fn a_feed_with_no_list_or_a_strange_one_changes_nothing_here_nor_in_the_update() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let mut keyring = Keyring::with(home.path(), Some(&samples.roots), None, 1);
    for list in [
        serde_json::Value::Null,
        serde_json::json!("words"),
        serde_json::json!({ "body": 1 }),
    ] {
        let said = feed(&list);

        assert!(!taken_from(home.path(), &said, &mut keyring), "{list}");
        assert_eq!(
            crate::update::published("1.60.0", &said, None).as_deref(),
            Some("1.61.0")
        );
    }
    assert!(!home.path().join(LIST).exists());
}

mod before {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Oldest {
        pub latest: String,
        #[serde(default)]
        pub latest_prerelease: Option<String>,
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Published {
        pub latest: String,
        #[serde(default)]
        pub latest_prerelease: Option<String>,
        #[serde(default)]
        pub published: Option<jiff::Timestamp>,
        #[serde(default)]
        pub feeds: Option<Vec<String>>,
    }

    pub const READ_AT_MOST: usize = 16 * 1024;
}

#[test]
fn a_copy_published_before_the_list_reads_the_feed_with_a_real_one_in_it() {
    let mut said: serde_json::Value = serde_json::from_str(
        r#"{"schema":1,"latest":"1.61.0","latestPrerelease":"1.62.0-rc.1","published":"2026-12-18T23:17:15Z","feeds":["https://www.tisty.app/update/","https://rgment.dev/update/tisty/","https://raw.githubusercontent.com/rgdevment/Tisty/manifest/"]}"#,
    )
    .unwrap();
    said["pluginKeys"] = serde_json::to_value(&samples().signed["rotated"]).unwrap();
    let said = serde_json::to_string_pretty(&said).unwrap();

    let oldest: before::Oldest = serde_json::from_str(&said).unwrap();
    let published: before::Published = serde_json::from_str(&said).unwrap();

    assert!(
        said.len() + 3 * 1024 < before::READ_AT_MOST,
        "{}",
        said.len()
    );
    assert_eq!(oldest.latest, "1.61.0");
    assert_eq!(oldest.latest_prerelease.as_deref(), Some("1.62.0-rc.1"));
    assert_eq!(published.latest, oldest.latest);
    assert_eq!(published.latest_prerelease, oldest.latest_prerelease);
    assert!(published.published.is_some());
    assert_eq!(published.feeds.unwrap().len(), 3);
}
