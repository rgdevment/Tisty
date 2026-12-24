use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::*;
use crate::samples::package;

fn files() -> Contents {
    let sampled = package("brainsty", "1.0.0", b"x");
    let contents = Contents::from([
        ("manifest.json".to_owned(), sampled.manifest().to_vec()),
        ("app.js".to_owned(), b"x".to_vec()),
    ]);
    assert_eq!(
        Package::from_contents(contents.clone()).unwrap().print(),
        sampled.print()
    );
    contents
}

fn zipped(contents: &Contents, method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in contents {
        let options = SimpleFileOptions::default().compression_method(method);
        writer.start_file(name.as_str(), options).unwrap();
        writer.write_all(body).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn zip() -> Vec<u8> {
    zipped(&files(), CompressionMethod::Stored)
}

fn pinned(id: &str, version: &str, sha: &str) -> String {
    format!(r#"{{"{id}":{{"version":"{version}","sha256":"{sha}"}}}}"#)
}

fn home_of(pins: &str) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join(PINS), pins).unwrap();
    home
}

fn fixed(zip: &[u8]) -> tempfile::TempDir {
    home_of(&pinned("brainsty", "1.0.0", &sha256(zip)))
}

fn put_brought(home: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(home.join(BROUGHT)).unwrap();
    std::fs::write(home.join(BROUGHT).join(name), bytes).unwrap();
}

#[test]
fn a_pinned_official_not_brought_says_how_to_bring_it() {
    let home = fixed(&zip());

    let fault = brought(home.path()).unwrap_err();

    assert!(matches!(fault, Fault::NotBrought { .. }), "{fault:?}");
    assert!(
        fault.to_string().contains("cargo run -p tisty-officials"),
        "{fault}"
    );
}

#[test]
fn a_zip_whose_path_climbs_out_is_refused_though_its_sha256_is_the_pinned_one() {
    let mut contents = files();
    contents.insert("../x".to_owned(), b"x".to_vec());
    let climbing = zipped(&contents, CompressionMethod::Stored);
    let home = fixed(&climbing);
    put_brought(home.path(), "brainsty-1.0.0.zip", &climbing);

    let fault = brought(home.path()).unwrap_err();

    assert!(
        matches!(
            &fault,
            Fault::Refused {
                why: Refusal::BadPath(path),
                ..
            } if path == "../x"
        ),
        "{fault:?}"
    );
}

#[test]
fn a_pinned_official_prints_over_the_one_in_the_folder_and_the_rest_come_from_the_folder() {
    let (home, plugins) = (fixed(&zip()), tempfile::tempdir().unwrap());
    put_brought(home.path(), "brainsty-1.0.0.zip", &zip());
    let folder = [("brainsty", b"y"), ("agents", b"z")];
    for (id, app) in folder {
        let laid = plugins.path().join(id).join("package");
        std::fs::create_dir_all(&laid).unwrap();
        let sampled = package(id, "1.0.0", app);
        std::fs::write(laid.join("manifest.json"), sampled.manifest()).unwrap();
        std::fs::write(laid.join("app.js"), app).unwrap();
    }

    let all = prints(plugins.path(), home.path()).unwrap();

    assert_eq!(
        all,
        [
            (
                "agents".to_owned(),
                package("agents", "1.0.0", b"z").print()
            ),
            (
                "brainsty".to_owned(),
                package("brainsty", "1.0.0", b"x").print()
            ),
        ]
    );
}

#[test]
fn pins_that_cannot_be_trusted_as_written_are_refused() {
    let none = tempfile::tempdir().unwrap();
    assert!(matches!(pins(none.path()), Err(Fault::Unreadable(_))));
    let hash = "a".repeat(64);
    let extra = format!(r#"{{"brainsty":{{"version":"1.0.0","sha256":"{hash}","url":"x"}}}}"#);
    for unreadable in ["not json", extra.as_str()] {
        let home = home_of(unreadable);
        assert!(
            matches!(pins(home.path()), Err(Fault::Unreadable(_))),
            "{unreadable}"
        );
    }
    for stranger in ["kanban-board", "tisty"] {
        let home = home_of(&pinned(stranger, "1.0.0", &hash));
        assert!(
            matches!(pins(home.path()), Err(Fault::Stranger(id)) if id == stranger),
            "{stranger}"
        );
    }
    for bad in ["A".repeat(64), "a".repeat(63)] {
        let home = home_of(&pinned("brainsty", "1.0.0", &bad));
        assert!(matches!(pins(home.path()), Err(Fault::BadHash(_))), "{bad}");
    }
}

#[cfg(feature = "officials")]
mod bringing {
    use std::cell::RefCell;

    use super::*;
    use crate::keys::Keys;
    use crate::samples::{UNTIL, list, sample, seal};
    use crate::trust::SealFault;

    const NOW: u64 = UNTIL - 1;
    const ZIP_URL: &str = "https://github.com/rgment-dev/tisty-plugins/releases/download/brainsty-v1.0.0/brainsty-1.0.0.zip";

    struct Release {
        zip: Result<Vec<u8>, String>,
        seal: Result<Vec<u8>, String>,
        asked: RefCell<Vec<(String, u64)>>,
    }

    impl Release {
        fn of(zip: Vec<u8>) -> Self {
            Self {
                zip: Ok(zip),
                seal: Ok(seal("posing")),
                asked: RefCell::default(),
            }
        }

        fn bring(&self, home: &Path, keys: Option<&Keys>, now: u64) -> Result<Pins, Fault> {
            bring(home, Trust { keys, now }, |url, most| {
                self.asked.borrow_mut().push((url.to_owned(), most));
                if url.ends_with(".seal.json") {
                    self.seal.clone()
                } else {
                    self.zip.clone()
                }
            })
        }
    }

    fn refused(home: &Path, release: &Release, keys: &Keys, now: u64) -> Fault {
        let fault = release.bring(home, Some(keys), now).unwrap_err();
        assert!(
            matches!(brought(home), Err(Fault::NotBrought { .. })),
            "something was kept after {fault}"
        );
        fault
    }

    fn seal_fault(release: &Release, keys: &Keys, now: u64) -> SealFault {
        let home = fixed(&zip());
        match refused(home.path(), release, keys, now) {
            Fault::Refused {
                why: Refusal::Seal(fault),
                ..
            } => fault,
            other => panic!("expected a seal fault, got {other:?}"),
        }
    }

    #[test]
    fn a_signed_release_of_a_pinned_official_is_kept_and_gives_its_files_and_print() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));

        let pins = release
            .bring(home.path(), Some(&list("list")), NOW)
            .unwrap();

        assert_eq!(pins.keys().collect::<Vec<_>>(), ["brainsty"]);
        assert_eq!(brought(home.path()).unwrap()["brainsty"], files());
        let none = tempfile::tempdir().unwrap();
        assert_eq!(
            prints(none.path(), home.path()).unwrap(),
            [(
                "brainsty".to_owned(),
                package("brainsty", "1.0.0", b"x").print()
            )]
        );
    }

    #[test]
    fn only_the_release_of_the_pinned_version_is_asked_for_and_each_download_has_a_limit() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));

        release
            .bring(home.path(), Some(&list("list")), NOW)
            .unwrap();

        assert_eq!(
            *release.asked.borrow(),
            [
                (ZIP_URL.to_owned(), LIMITS.packed_bytes),
                (format!("{ZIP_URL}.seal.json"), SEAL_AT_MOST as u64),
            ]
        );
    }

    #[test]
    fn a_zip_with_other_bytes_than_the_pinned_ones_is_refused() {
        let home = fixed(&zip());
        let other = Release::of(zipped(&files(), CompressionMethod::Deflated));

        let fault = refused(home.path(), &other, &list("list"), NOW);

        assert!(matches!(fault, Fault::OtherBytes { .. }), "{fault:?}");
    }

    #[test]
    fn a_seal_the_community_key_of_this_tisty_did_not_sign_is_refused() {
        let mut keys = list("list");
        keys.community = list("rotated").community;
        assert_eq!(
            seal_fault(&Release::of(zip()), &keys, NOW),
            SealFault::Broken
        );

        let mut swapped = sample("posing").clone();
        swapped.signature = sample("not-its-own").signature.clone();
        let release = Release {
            seal: Ok(serde_json::to_vec(&swapped).unwrap()),
            ..Release::of(zip())
        };
        assert_eq!(seal_fault(&release, &list("list"), NOW), SealFault::Broken);
    }

    #[test]
    fn a_seal_given_with_no_review_is_not_enough_for_an_official() {
        let home = fixed(&zip());
        let release = Release {
            seal: Ok(seal("own-listed")),
            ..Release::of(zip())
        };

        let fault = refused(home.path(), &release, &list("list"), NOW);

        assert!(
            matches!(&fault, Fault::NotReviewed(id) if id == "brainsty"),
            "{fault:?}"
        );
    }

    #[test]
    fn once_a_key_of_the_officials_is_named_only_what_it_signs_is_kept() {
        let keys = list("naming-officials");
        let by_the_community = Release::of(zip());
        assert_eq!(seal_fault(&by_the_community, &keys, NOW), SealFault::Broken);

        let own = Release {
            seal: Ok(seal("own")),
            ..Release::of(zip())
        };
        let home = fixed(&zip());
        own.bring(home.path(), Some(&keys), NOW).unwrap();
        assert_eq!(brought(home.path()).unwrap()["brainsty"], files());
        assert_eq!(seal_fault(&own, &list("list"), NOW), SealFault::Broken);
    }

    #[test]
    fn a_revoked_key_an_expired_key_or_a_print_taken_back_vouches_for_no_official() {
        let release = Release::of(zip());
        assert_eq!(
            seal_fault(&release, &list("rotated"), NOW),
            SealFault::Revoked
        );
        assert_eq!(
            seal_fault(&release, &list("list"), UNTIL + 1),
            SealFault::Expired
        );
        let mut keys = list("list");
        keys.packages
            .push(package("brainsty", "1.0.0", b"x").print());
        assert_eq!(seal_fault(&release, &keys, NOW), SealFault::TakenBack);
    }

    #[test]
    fn a_release_without_a_readable_seal_is_refused() {
        for unread in [Vec::new(), b"not json".to_vec()] {
            let release = Release {
                seal: Ok(unread),
                ..Release::of(zip())
            };
            assert_eq!(
                seal_fault(&release, &list("list"), NOW),
                SealFault::Unreadable
            );
        }
        let home = fixed(&zip());
        let release = Release {
            seal: Err("it answered 404".to_owned()),
            ..Release::of(zip())
        };
        let fault = refused(home.path(), &release, &list("list"), NOW);
        assert!(
            matches!(&fault, Fault::NotDownloaded { url, .. } if url.ends_with(".seal.json")),
            "{fault:?}"
        );
    }

    #[test]
    fn a_zip_holding_another_id_or_version_than_the_pinned_one_is_refused() {
        for (id, version) in [("agents", "1.0.0"), ("brainsty", "1.1.0")] {
            let home = home_of(&pinned(id, version, &sha256(&zip())));

            let fault = refused(home.path(), &Release::of(zip()), &list("list"), NOW);

            assert!(
                matches!(&fault, Fault::Another { found, .. } if found == "brainsty 1.0.0"),
                "{fault:?}"
            );
        }
    }

    #[test]
    fn with_no_network_nothing_is_kept_and_the_address_is_named() {
        let home = fixed(&zip());
        let release = Release {
            zip: Err("no route".to_owned()),
            ..Release::of(zip())
        };

        let fault = refused(home.path(), &release, &list("list"), NOW);

        assert!(
            matches!(&fault, Fault::NotDownloaded { url, why } if url == ZIP_URL && why == "no route"),
            "{fault:?}"
        );
    }

    #[test]
    fn without_keys_nothing_is_downloaded() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));

        let fault = release.bring(home.path(), None, NOW).unwrap_err();

        assert!(matches!(fault, Fault::NoKeys), "{fault:?}");
        assert!(release.asked.borrow().is_empty());
    }

    #[test]
    fn with_nothing_pinned_nothing_is_asked_made_or_needed() {
        let (home, release) = (home_of("{}"), Release::of(zip()));

        assert!(release.bring(home.path(), None, NOW).unwrap().is_empty());

        assert!(release.asked.borrow().is_empty());
        assert!(!home.path().join(BROUGHT).exists());
        assert!(brought(home.path()).unwrap().is_empty());
    }

    #[test]
    fn what_is_already_brought_and_holds_is_not_downloaded_again() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));
        let keys = list("list");
        release.bring(home.path(), Some(&keys), NOW).unwrap();
        release.asked.borrow_mut().clear();

        release.bring(home.path(), Some(&keys), NOW).unwrap();

        assert!(release.asked.borrow().is_empty());
    }

    #[test]
    fn a_kept_zip_altered_on_disk_is_refused_and_brought_again() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));
        let keys = list("list");
        release.bring(home.path(), Some(&keys), NOW).unwrap();
        put_brought(home.path(), "brainsty-1.0.0.zip", b"altered");
        release.asked.borrow_mut().clear();

        let fault = brought(home.path()).unwrap_err();
        release.bring(home.path(), Some(&keys), NOW).unwrap();

        assert!(matches!(fault, Fault::OtherBytes { .. }), "{fault:?}");
        assert_eq!(release.asked.borrow().len(), 2);
        assert_eq!(brought(home.path()).unwrap()["brainsty"], files());
    }

    #[test]
    fn a_kept_zip_whose_key_was_revoked_since_is_no_longer_there_for_a_build() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));
        release
            .bring(home.path(), Some(&list("list")), NOW)
            .unwrap();
        assert!(brought(home.path()).is_ok());

        refused(home.path(), &release, &list("rotated"), NOW);
    }

    #[test]
    fn a_kept_zip_with_no_seal_beside_it_is_brought_again() {
        let (home, release) = (fixed(&zip()), Release::of(zip()));
        put_brought(home.path(), "brainsty-1.0.0.zip", &zip());

        release
            .bring(home.path(), Some(&list("list")), NOW)
            .unwrap();

        assert_eq!(release.asked.borrow().len(), 2);
        let kept = home
            .path()
            .join(BROUGHT)
            .join("brainsty-1.0.0.zip.seal.json");
        assert_eq!(std::fs::read(kept).unwrap(), seal("posing"));
    }
}
