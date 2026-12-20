use super::*;

fn wrote(at: &std::path::Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let one = at.join(name);
    std::fs::write(&one, bytes).unwrap();
    one
}

#[test]
fn what_an_assistant_may_keep_is_anything_whose_bytes_match_its_name() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path();

    let png = wrote(at, "shot.png", b"\x89PNG\r\n\x1a\nrest of it");
    let pdf = wrote(at, "invoice.pdf", b"%PDF-1.7 and the rest");
    let note = wrote(at, "notes.md", b"# what the group said\n\nbring card stock");
    for one in [&png, &pdf, &note] {
        assert!(fit_to_keep(one).is_ok(), "{}", one.display());
    }

    let code = wrote(at, "subir.py", b"import os\n\nprint(os.getcwd())\n");
    let stack = wrote(
        at,
        "compose.yaml",
        b"services:\n  db:\n    image: postgres\n",
    );
    let conf = wrote(at, "vpn.conf", b"[main]\nserver=vpn.example.com");
    let built = wrote(at, "tisty.exe", b"MZ\x90\x00this is a binary");
    for one in [&code, &stack, &conf, &built] {
        assert!(fit_to_keep(one).is_ok(), "{}", one.display());
    }

    let p12 = wrote(at, "privada.p12", &[0x30, 0x82, 0x0A, 0x00]);
    let pem = wrote(at, "key.pem", b"-----BEGIN RSA PRIVATE KEY-----\nMIIEow\n");
    for one in [&p12, &pem] {
        assert!(fit_to_keep(one).is_ok(), "{}", one.display());
    }
}

#[test]
fn a_container_is_kept_when_its_bytes_say_it_is_one() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path();
    let mut tar = vec![0u8; 512];
    tar[257..262].copy_from_slice(b"ustar");

    let zip = wrote(at, "actas.zip", b"PKrest of it");
    let seven = wrote(at, "actas.7z", &[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C, 0x00]);
    let gz = wrote(at, "logs.gz", &[0x1F, 0x8B, 0x08, 0x00]);
    let tarred = wrote(at, "todo.tar", &tar);
    for one in [&zip, &seven, &gz, &tarred] {
        assert!(fit_to_keep(one).is_ok(), "{}", one.display());
    }

    let lying = wrote(at, "actas.zip", b"not a zip at all");
    let short = wrote(at, "todo.tar", b"nowhere near 512 bytes");
    for one in [&lying, &short] {
        assert!(fit_to_keep(one).is_err(), "{}", one.display());
    }
}

#[test]
fn a_file_dressed_as_another_kind_does_not_get_it_past() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path();

    let dressed = wrote(at, "holiday.png", &[0x30, 0x82, 0x0A, 0x00]);
    let also = wrote(
        at,
        "receipt.pdf",
        b"-----BEGIN PRIVATE KEY-----\nMIIEvQIBADAN\n",
    );
    assert!(
        fit_to_keep(&dressed).is_err(),
        "un p12 llamado .png no es un png"
    );
    assert!(
        fit_to_keep(&also).is_err(),
        "una clave llamada .pdf no es un pdf"
    );
}

fn paths(at: &std::path::Path) -> Paths {
    Paths::new(at.join("data"), at.join("config"))
}

#[test]
fn registering_twice_does_not_mint_a_second_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    let first = register(&paths).unwrap();
    let again = register(&paths).unwrap();

    assert_eq!(first, again);
    let events = crate::store::read_all(paths.store()).unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(&e.op, Op::DeviceJoin { .. }))
            .count(),
        1
    );
}

#[test]
fn an_agent_left_behind_with_the_old_history_is_minted_anew() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let lost = register(&paths).unwrap();

    crate::backup::set_aside(&paths, false).unwrap();
    assert_eq!(registered(&paths).unwrap(), Some(lost.clone()));

    let who = register(&paths).unwrap();
    assert_ne!(who, lost);
    let state = crate::State::replay(&crate::store::read_all(paths.store()).unwrap());
    assert!(state.agents.contains(&who));
    assert_eq!(registered(&paths).unwrap(), Some(who));
}

#[test]
fn an_empty_store_waiting_for_its_history_is_not_written_to() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let held = register(&paths).unwrap();
    crate::backup::set_aside(&paths, false).unwrap();
    let mut config = Config::load_or_init(&paths).unwrap();
    config.sync = Some(crate::config::Sync::folder(tmp.path().join("shared")));
    config.save(&paths).unwrap();

    assert_eq!(register(&paths).unwrap(), held);

    assert!(!crate::store::inhabited(paths.store()));
    assert_eq!(registered(&paths).unwrap(), Some(held));
}

#[test]
fn a_history_that_came_without_the_agent_lets_a_new_one_in() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let lost = register(&paths).unwrap();
    crate::backup::set_aside(&paths, false).unwrap();
    let mut config = Config::load_or_init(&paths).unwrap();
    config.sync = Some(crate::config::Sync::folder(tmp.path().join("shared")));
    config.save(&paths).unwrap();
    Store::open(paths.store(), DeviceId("dev_other".into()))
        .unwrap()
        .append(Op::DeviceJoin {
            d: DeviceId("dev_other".into()),
            k: Some(DeviceKind::Machine),
            p: None,
        })
        .unwrap();

    let who = register(&paths).unwrap();

    assert_ne!(who, lost);
    let state = crate::State::replay(&crate::store::read_all(paths.store()).unwrap());
    assert!(state.agents.contains(&who));
}

#[test]
fn an_agent_replaced_stays_retired_when_its_old_join_arrives_late() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let replaced = register(&paths).unwrap();
    let kept = tempfile::tempdir().unwrap();
    let from = paths.store().join(&replaced.0);
    for one in std::fs::read_dir(&from).unwrap() {
        let one = one.unwrap();
        std::fs::copy(one.path(), kept.path().join(one.file_name())).unwrap();
    }
    crate::backup::set_aside(&paths, false).unwrap();

    let who = register(&paths).unwrap();

    std::fs::create_dir_all(&from).unwrap();
    for one in std::fs::read_dir(kept.path()).unwrap() {
        let one = one.unwrap();
        std::fs::copy(one.path(), from.join(one.file_name())).unwrap();
    }
    let state = crate::State::replay(&crate::store::read_all(paths.store()).unwrap());
    assert!(
        state.assistants.contains(&replaced),
        "its words stay its own"
    );
    assert!(!state.agents.contains(&replaced));
    assert!(state.agents.contains(&who));
}

#[test]
fn an_agent_removed_from_another_machine_can_be_let_in_again() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let removed = register(&paths).unwrap();
    let config = Config::load_or_init(&paths).unwrap();
    Store::open(paths.store(), config.device_id.clone())
        .unwrap()
        .signing_with(crate::signing::mine(&paths, &config.device_id))
        .append(Op::DeviceRemove { d: removed.clone() })
        .unwrap();

    let who = register(&paths).unwrap();

    assert_ne!(who, removed);
    let events = crate::store::read_all(paths.store()).unwrap();
    assert!(crate::State::replay(&events).agents.contains(&who));
    assert!(crate::store::ledger(paths.store()).unwrap().may_write(&who));
}

#[test]
fn an_agent_joins_as_one_and_the_state_says_so() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    let who = register(&paths).unwrap();
    let state = crate::State::replay(&crate::store::read_all(paths.store()).unwrap());

    assert!(
        state.agents.contains(&who),
        "a machine would not be listed here"
    );
    assert!(state.devices.contains(&who));
}

#[test]
fn retiring_takes_the_voice_and_leaves_the_words() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let who = register(&paths).unwrap();

    let mut store = Store::open(paths.store(), who.clone()).unwrap();
    let id = ulid::Ulid::generate();
    store
        .append(Op::TaskAdd {
            id,
            d: crate::event::TaskAdd::new("what it filed", "a0"),
        })
        .unwrap();

    assert_eq!(retire(&paths).unwrap(), Some(who.clone()));
    assert_eq!(registered(&paths).unwrap(), None);

    let state = crate::State::replay(&crate::store::read_all(paths.store()).unwrap());
    assert!(state.tasks.contains_key(&id), "retiring is not a purge");
    assert!(!state.agents.contains(&who));
}

#[test]
fn retiring_when_none_was_registered_is_not_an_error() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(retire(&paths(tmp.path())).unwrap(), None);
}

#[test]
fn the_door_opens_by_default_until_the_person_chooses() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    let who = open_by_default(&paths).unwrap();

    assert!(who.is_some());
    assert_eq!(registered(&paths).unwrap(), who);
    assert_eq!(open_by_default(&paths).unwrap(), None);
}

#[test]
fn a_door_shut_before_the_choice_was_kept_stays_shut() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    register(&paths).unwrap();
    retire(&paths).unwrap();

    assert_eq!(open_by_default(&paths).unwrap(), None);
    assert_eq!(registered(&paths).unwrap(), None);
    assert_eq!(
        Config::load_or_init(&paths).unwrap().door_chosen,
        Some(false)
    );
}

#[test]
fn a_door_the_person_shut_stays_shut() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let mut config = Config::load_or_init(&paths).unwrap();
    config.door_chosen = Some(false);
    config.save(&paths).unwrap();

    assert_eq!(open_by_default(&paths).unwrap(), None);
    assert_eq!(registered(&paths).unwrap(), None);
}

fn headed(mark: &[u8]) -> Vec<u8> {
    let mut head = vec![b'-'; 320];
    head[..mark.len()].copy_from_slice(mark);
    head
}

fn marked(at: usize, mark: &[u8]) -> Vec<u8> {
    let mut head = vec![b'-'; 320];
    head[at..at + mark.len()].copy_from_slice(mark);
    head
}

#[test]
fn every_kind_is_known_by_the_bytes_it_opens_with() {
    let riff = |tail: &[u8]| {
        let mut head = headed(b"RIFF");
        head[8..12].copy_from_slice(tail);
        head
    };

    let known: Vec<(&str, Vec<u8>)> = vec![
        ("png", headed(b"\x89PNG\r\n\x1a\n")),
        ("jpg", headed(&[0xFF, 0xD8, 0xFF])),
        ("jpeg", headed(&[0xFF, 0xD8, 0xFF])),
        ("gif", headed(b"GIF87a")),
        ("gif", headed(b"GIF89a")),
        ("webp", riff(b"WEBP")),
        ("wav", riff(b"WAVE")),
        ("avif", marked(4, b"ftyp")),
        ("heic", marked(4, b"ftyp")),
        ("mp4", marked(4, b"ftyp")),
        ("m4v", marked(4, b"ftyp")),
        ("mov", marked(4, b"ftyp")),
        ("m4a", marked(4, b"ftyp")),
        ("webm", headed(&[0x1A, 0x45, 0xDF, 0xA3])),
        ("ogv", headed(b"OggS")),
        ("ogg", headed(b"OggS")),
        ("mp3", headed(b"ID3")),
        ("mp3", headed(&[0xFF, 0xE0])),
        ("pdf", headed(b"%PDF-")),
        ("docx", headed(&[0x50, 0x4B])),
        ("xlsx", headed(&[0x50, 0x4B])),
        ("pptx", headed(&[0x50, 0x4B])),
        ("odt", headed(&[0x50, 0x4B])),
        ("ods", headed(&[0x50, 0x4B])),
        ("zip", headed(&[0x50, 0x4B])),
        ("7z", headed(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C])),
        ("gz", headed(&[0x1F, 0x8B])),
        ("tgz", headed(&[0x1F, 0x8B])),
        ("tar", marked(257, b"ustar")),
    ];

    for (kind, head) in known {
        assert!(
            signed_as(kind, &head),
            "{kind} was not read from its own bytes"
        );
    }
}

#[test]
fn a_name_that_lies_about_its_bytes_is_refused() {
    let plain = vec![b'-'; 320];

    for kind in [
        "png", "jpg", "jpeg", "gif", "webp", "wav", "avif", "heic", "mp4", "m4v", "mov", "m4a",
        "webm", "ogv", "ogg", "mp3", "pdf", "docx", "xlsx", "pptx", "odt", "ods", "zip", "7z",
        "gz", "tgz", "tar",
    ] {
        assert!(
            !signed_as(kind, &plain),
            "{kind} took bytes that are not its own"
        );
    }
}

#[test]
fn a_signature_that_runs_off_the_end_is_no_signature() {
    assert!(!signed_as("webp", b"RIFF"));
    assert!(!signed_as("wav", b"RIFF"));
    assert!(!signed_as("mp4", b"ftyp"));
    assert!(!signed_as("tar", b"ustar"));
    assert!(!signed_as("mp3", &[0xFF]));
}

#[test]
fn a_kind_with_no_signature_of_its_own_is_taken_at_its_word() {
    assert!(signed_as("md", &vec![b'-'; 320]));
    assert!(signed_as("txt", b""));
    assert!(signed_as("rs", b"fn main() {}"));
}

#[test]
fn a_file_cut_back_to_its_bare_signature_is_refused() {
    let mut webp = b"RIFF----WEBP".to_vec();
    assert!(!signed_as("webp", &webp));
    webp.push(b'-');
    assert!(signed_as("webp", &webp));

    let mut wav = b"RIFF----WAVE".to_vec();
    assert!(!signed_as("wav", &wav));
    wav.push(b'-');
    assert!(signed_as("wav", &wav));

    let mut ftyp = b"----ftyp----".to_vec();
    assert!(!signed_as("mp4", &ftyp));
    assert!(!signed_as("m4a", &ftyp));
    ftyp.push(b'-');
    assert!(signed_as("mp4", &ftyp));
    assert!(signed_as("m4a", &ftyp));

    let mut tar = vec![b'-'; 262];
    tar[257..262].copy_from_slice(b"ustar");
    assert!(!signed_as("tar", &tar));
    tar.push(b'-');
    assert!(signed_as("tar", &tar));
}

#[test]
fn an_mp3_frame_is_read_by_the_bits_that_are_set_and_not_the_ones_that_are_not() {
    assert!(signed_as("mp3", &headed(&[0xFF, 0xFB])));
    assert!(signed_as("mp3", &headed(&[0xFF, 0xE0])));
    assert!(!signed_as("mp3", &headed(&[0xFF, 0x1F])));
}

fn guarded_by(word: &str) -> String {
    format!("DATABASE_URL=postgres://admin:{word}@db.example.com/app\n")
}

#[test]
fn what_reads_as_a_credential_is_told() {
    let told = |text: &str| secrets_in(text.as_bytes());

    let aws = told("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMIK7MDENGbPxRfiCYEXAMPLEKEY\n");
    assert_eq!(aws.len(), 1);
    assert_eq!(aws[0].named, "AWS_SECRET_ACCESS_KEY");

    let prefixed = told("ghp_1234567890abcdefghijklmnopqrstuvwx\n");
    assert_eq!(prefixed.len(), 1);
    assert_eq!(prefixed[0].named, "ghp_");

    let linked = told(&guarded_by("Sup3rSecret"));
    assert_eq!(linked.len(), 1);
    assert_eq!(linked[0].why, "a link with a password written into it");

    assert_eq!(told("-----BEGIN PRIVATE KEY-----\nMIIEow\n").len(), 1);
    assert_eq!(
        secrets_in(&[0x30, 0x82, 0x0A, 0x00, 0x02, 0x01, 0x00]).len(),
        1
    );
    assert!(secrets_in(&[0x30, 0x82, 0x0A, 0x00, 0x30, 0x82, 0x09]).is_empty());
}

#[test]
fn a_credential_inside_a_curl_command_is_told() {
    let told = secrets_in(
        concat!(
            "curl --location 'https://api.example.com/v1/authorization' \\\n",
            "--data-urlencode 'client_id=0vJ3GFoQ3aJg63Afw7Np' \\\n",
            "--data-urlencode 'client_secret=ZopA2QFclbDy1fTrYSC5ehj8UfQ5JE2f' \\\n",
            "--header 'Authorization: Bearer WtWZWVHA7ktMRtk2mQhw8gCzbugr' \\\n",
        )
        .as_bytes(),
    );

    let named: Vec<&str> = told.iter().map(|one| one.named.as_str()).collect();
    assert_eq!(named, ["client_secret", "Authorization"]);

    let quoted = secrets_in(b"-d data='sk_live_abc123def456ghi789jkl' \\\n");
    assert_eq!(
        quoted.len(),
        1,
        "a known prefix inside quotes on a continued line"
    );
    assert_eq!(quoted[0].named, "data");
}

#[test]
fn what_only_looks_like_a_credential_is_left_alone() {
    let quiet = |text: &str| {
        let found = secrets_in(text.as_bytes());
        assert!(
            found.is_empty(),
            "{text:?} was told as {}",
            found.first().map(|one| one.why).unwrap_or_default()
        );
    };

    quiet("API_KEY=${MyToken1}\nAUTH_TOKEN=${OtherValue2}\n");
    quiet("API_KEY=$(read MyToken1)\nAUTH_TOKEN=$(read Other2)\n");
    quiet("SECRET_PATH=./Config/Local1\nTOKEN_FILE=../Shared/Creds2\n");
    quiet("PASSWORD=~/Keys/mine1\nTOKEN=<YourValue1>\n");
    quiet("BUILD_ID=a1b2c3D4e5f6xyz\nRELEASE_TAG=v2Beta7xyzQ\n");
    quiet("HOMEPAGE=https://example.com/a/very/long/path\nDOCS_URL=https://docs.example.com/x\n");
    quiet("PASSWORD=abc\nTOKEN=xy\n");
    quiet("SECRET=one two three four\nTOKEN=five six seven\n");
    quiet("my-key!=Sup3rSecretValue1234567890\n");
    quiet("SECRET=abcdefghijklmnop\nTOKEN=qrstuvwxyzabcdef\n");
}

#[test]
fn the_identity_an_agent_registered_is_the_one_read_back() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    assert_eq!(registered(&paths).unwrap(), None);

    let who = register(&paths).unwrap();
    assert_eq!(registered(&paths).unwrap(), Some(who));
}

#[test]
fn what_an_assistant_may_take_comes_from_outside_the_store() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    std::fs::create_dir_all(paths.data()).unwrap();

    let outside = wrote(tmp.path(), "shot.png", b"\x89PNG\r\n\x1a\nrest of it");
    assert_eq!(
        may_attach(&outside, &paths).unwrap(),
        outside.canonicalize().unwrap()
    );

    let inside = wrote(paths.data(), "shot.png", b"\x89PNG\r\n\x1a\nrest of it");
    assert!(may_attach(&inside, &paths).is_err());

    assert!(may_attach(&tmp.path().join("nowhere.png"), &paths).is_err());
}

#[test]
fn a_placeholder_written_into_the_middle_is_still_a_placeholder() {
    let quiet = |text: &str| {
        let found = secrets_in(text.as_bytes());
        assert!(
            found.is_empty(),
            "{text:?} was told as {}",
            found.first().map(|one| one.why).unwrap_or_default()
        );
    };

    quiet("SECRET=abc${VAR}defGH1\nTOKEN=xyz${OTHER}uvwJK2\n");
    quiet("SECRET=abc$(cat one)dGH1\nTOKEN=xyz$(cat two)uJK2\n");
    quiet("SECRET=One Two Three4\nTOKEN=Four Five Six7\n");
    quiet("PASSWORD=aB3\nTOKEN=cD4\n");
    quiet("AUTH_URL=https://Example.com/Path1\nTOKEN_URL=https://Other.com/Way2\n");
}

#[test]
fn a_value_as_long_as_the_shortest_allowed_is_still_read() {
    let found = secrets_in("SECRET=aB3dEf7h\nTOKEN=jK5mNp9q\n".as_bytes());
    assert_eq!(found.len(), 2);
}

#[test]
fn a_link_whose_password_is_too_short_to_be_one_is_left_alone() {
    let found = secrets_in(guarded_by("sh0Rt").as_bytes());
    assert!(found.is_empty());
}

#[test]
fn a_key_needs_the_line_it_opens_with_and_not_just_its_name() {
    assert!(secrets_in(b"note: my PRIVATE KEY is in the safe upstairs\n").is_empty());
    assert!(secrets_in(b"we keep the CERTIFICATE in the drawer downstairs\n").is_empty());
}

#[test]
fn a_key_is_told_at_the_line_it_opens_on() {
    let deep = secrets_in(b"first line\nsecond line\n-----BEGIN PRIVATE KEY-----\nMIIEow\n");
    assert_eq!(deep.len(), 1);
    assert_eq!(deep[0].line, 3);

    let top = secrets_in(b"-----BEGIN PRIVATE KEY-----\nMIIEow\n");
    assert_eq!(top[0].line, 1);
}

#[test]
fn what_an_assistant_may_read_comes_from_outside_the_store() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    std::fs::create_dir_all(paths.data()).unwrap();

    let outside = wrote(tmp.path(), "notes.md", b"# what the group said");
    assert_eq!(
        may_reach(&outside, &paths).unwrap(),
        outside.canonicalize().unwrap()
    );

    let inside = wrote(paths.data(), "notes.md", b"# what the group said");
    assert!(may_reach(&inside, &paths).is_err());

    assert!(may_reach(&tmp.path().join("nowhere.md"), &paths).is_err());
}

#[test]
fn the_places_an_assistant_may_reach_are_real_and_named() {
    let roots = reachable();

    assert!(!roots.is_empty());
    for one in &roots {
        assert!(
            one.is_absolute(),
            "{} is not an absolute path",
            one.display()
        );
        assert!(one.exists(), "{} is not there", one.display());
    }
    assert!(roots.contains(&std::env::temp_dir().canonicalize().unwrap()));
}

#[test]
fn minting_an_agent_has_its_host_speak_for_it_in_the_hosts_own_history() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    let who = register(&paths).unwrap();

    let config = Config::load_or_init(&paths).unwrap();
    let log = crate::store::read_all(paths.store()).unwrap();
    let said = log.iter().find_map(|one| match &one.op {
        Op::DeviceHost { d, of, p: Some(p) } if one.device == config.device_id => {
            Some((d.clone(), of.clone(), p.clone()))
        }
        _ => None,
    });
    assert_eq!(
        said,
        Some((
            who.clone(),
            config.device_id.clone(),
            crate::signing::shown_kept(&paths, &who).unwrap()
        )),
        "the host did not write its agent's key in its own history"
    );
    assert_eq!(config.agent_vouched, Some(who));
    assert!(
        vouch(&config, &paths, &log).is_none(),
        "a window opening later would say it a second time"
    );
}

#[test]
fn an_agent_from_before_hosts_spoke_is_spoken_for_once_with_the_key_it_already_has() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let mut config = Config::load_or_init(&paths).unwrap();
    let who = DeviceId(crate::config::new_device_id());
    let key = crate::signing::shown(&crate::signing::mine(&paths, &who).unwrap());
    let mut theirs = Store::open(paths.store(), who.clone())
        .unwrap()
        .signing_with(crate::signing::mine(&paths, &who));
    theirs
        .append(Op::DeviceJoin {
            d: who.clone(),
            k: Some(DeviceKind::Agent),
            p: Some(key.clone()),
        })
        .unwrap();
    config.agent_id = Some(who.clone());

    let log = crate::store::read_all(paths.store()).unwrap();
    assert_eq!(vouch(&config, &paths, &log), Some(key.clone()));

    speak_for(&paths, &mut config, key).unwrap();
    let log = crate::store::read_all(paths.store()).unwrap();
    assert!(vouch(&config, &paths, &log).is_none());
    assert_eq!(config.agent_vouched, Some(who));
}

#[test]
fn speaking_for_an_agent_never_makes_up_a_key_it_lost() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let mut config = Config::load_or_init(&paths).unwrap();
    let who = DeviceId(crate::config::new_device_id());
    let mut theirs = Store::open(paths.store(), who.clone()).unwrap();
    theirs
        .append(Op::DeviceJoin {
            d: who.clone(),
            k: Some(DeviceKind::Agent),
            p: None,
        })
        .unwrap();
    config.agent_id = Some(who.clone());

    let log = crate::store::read_all(paths.store()).unwrap();
    assert!(vouch(&config, &paths, &log).is_none());
    assert!(
        crate::signing::shown_kept(&paths, &who).is_none(),
        "asking what the agent signs with minted it a key"
    );
}

#[test]
fn a_machine_with_no_agent_speaks_for_nobody() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let config = Config::load_or_init(&paths).unwrap();
    assert!(vouch(&config, &paths, &[]).is_none());
}

#[test]
fn a_door_nobody_knocked_on_tells_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(knocked(&paths(tmp.path())), None);
}

#[test]
fn a_knock_is_kept_with_who_knocked_and_when() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());

    knock(&paths, Some("Claude Code")).unwrap();

    let heard = knocked(&paths).unwrap();
    assert_eq!(heard.by.as_deref(), Some("Claude Code"));
    assert!(paths.private().join("knocked.json").is_file());
    knock(&paths, None).unwrap();
    assert_eq!(knocked(&paths).unwrap().by, None);
}

#[test]
fn the_same_hand_knocking_within_a_minute_is_the_same_knock() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    let first: jiff::Timestamp = "2026-10-19T10:00:00Z".parse().unwrap();

    knocked_at(&paths, Some("Codex"), first).unwrap();
    knocked_at(
        &paths,
        Some("Codex"),
        "2026-10-19T10:00:30Z".parse().unwrap(),
    )
    .unwrap();
    assert_eq!(knocked(&paths).unwrap().at, first);

    let later: jiff::Timestamp = "2026-10-19T10:01:30Z".parse().unwrap();
    knocked_at(&paths, Some("Codex"), later).unwrap();
    assert_eq!(knocked(&paths).unwrap().at, later);

    let other: jiff::Timestamp = "2026-10-19T10:01:40Z".parse().unwrap();
    knocked_at(&paths, Some("Claude Code"), other).unwrap();
    let heard = knocked(&paths).unwrap();
    assert_eq!(heard.at, other);
    assert_eq!(heard.by.as_deref(), Some("Claude Code"));
}

#[test]
fn a_knock_left_unreadable_tells_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(tmp.path());
    std::fs::create_dir_all(paths.private()).unwrap();
    std::fs::write(paths.private().join("knocked.json"), b"{not json").unwrap();

    assert_eq!(knocked(&paths), None);
    knock(&paths, Some("Codex")).unwrap();
    assert_eq!(knocked(&paths).unwrap().by.as_deref(), Some("Codex"));
}

#[test]
fn a_certificate_in_a_document_hides_none_of_the_keys_beside_it() {
    let text = "-----BEGIN CERTIFICATE-----\nnot a certificate\n-----END CERTIFICATE-----\n\nAWS_SECRET_ACCESS_KEY=wJalrXUtnFEMIK7MDENGbPxRfiCYEXAMPLEKEY\n";
    let found = secrets_in(text.as_bytes());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].named, "AWS_SECRET_ACCESS_KEY");
    assert!(
        secrets_in(b"-----BEGIN PUBLIC KEY-----\nMIIBIjAN\n\nkeep the private key offline\n")
            .is_empty()
    );
}

#[test]
fn a_document_says_its_keys_in_markdown_and_in_spanish_too() {
    // Put together here, so the forge's own secret scanning never takes the made-up key for a real one.
    let paying = ["sk", "live", "51HyXoTqLmNpQrStUvWxYz0123"].join("_");
    let bold = secrets_in(format!("**API_KEY**: {paying}\n").as_bytes());
    assert_eq!(bold[0].named, "API_KEY");
    let spanish = secrets_in("Contraseña: Hunter2xQ9mZ\nClave: N0vi3mbreAzul7\n".as_bytes());
    assert_eq!(spanish.len(), 2);
    let within = secrets_in(format!("La de pagos es `{paying}`, no la compartas.\n").as_bytes());
    assert_eq!(within[0].named, "sk_live_");
}

#[test]
fn a_key_is_a_word_of_its_own_and_not_part_of_another() {
    assert!(secrets_in(b"Hotkey: CtrlShiftK9\nKeyword: Foo123bar\n").is_empty());
    assert_eq!(
        secrets_in(b"SSH_KEY=AbC123dEf456gHi789\nsigningKey=Zz9Yy8Xx7Ww6Vv5\n").len(),
        2
    );
}

#[test]
fn a_key_glued_to_its_name_or_after_an_acronym_is_still_a_key() {
    for named in ["SSHKey", "AWSKey", "accesskey", "appkey", "MASTERKEY"] {
        let text = format!("{named}=AbC123dEf456gHi789\nother_{named}=Zz9Yy8Xx7Ww6Vv5\n");
        assert_eq!(secrets_in(text.as_bytes()).len(), 2, "{named}");
    }
    assert!(secrets_in(b"monkey: Banana12Split\nwhiskey: Lagavulin16yo\n").is_empty());
}

#[test]
fn a_prefix_in_prose_needs_a_token_after_it() {
    let placeholder = format!(
        "Replace {}_XXXXXXXXXXXXXXXXXXXXXXXX with your own.",
        "sk_test"
    );
    for one in [
        "Set npm_config_user_agent_string before running it.",
        &placeholder,
    ] {
        assert!(secrets_in(one.as_bytes()).is_empty(), "{one}");
    }
}

#[test]
fn a_certificate_alone_is_no_key_itself() {
    let certificate = "-----BEGIN CERTIFICATE-----\nnot a certificate\n-----END CERTIFICATE-----\n";
    assert!(a_key_itself(certificate.as_bytes()).is_none());
    let deep = [
        "notes",
        "",
        "-----BEGIN EC PRIVATE KEY-----",
        "not a key",
        "",
    ]
    .join("\n");
    assert_eq!(a_key_itself(deep.as_bytes()).map(|one| one.line), Some(3));
}

#[test]
fn an_aws_key_id_of_letters_alone_is_still_a_key_in_prose() {
    let id = ["AKIA", "IOSFODNNABCDEFGH"].concat();
    assert_eq!(
        secrets_in(format!("The key id is {id}, keep it safe.").as_bytes()).len(),
        1
    );
    assert!(
        secrets_in(
            b"PUBLICKEY=AbC123dEf456gHi789
Turnkey: Ready2Go99x
"
        )
        .is_empty()
    );
}

#[test]
fn a_client_is_known_by_its_id_its_alias_or_a_version_after_a_slash() {
    assert_eq!(client_id("openclaw-bundle-mcp"), Some("openclaw"));
    assert_eq!(client_id("OpenClaw-Bundle-MCP"), Some("openclaw"));
    assert_eq!(client_id("openclaw"), Some("openclaw"));
    assert_eq!(client_id("openclaw/1.2.3"), Some("openclaw"));
    assert_eq!(client_id("crush"), Some("crush"));
    assert_eq!(client_id("  Crush  "), Some("crush"));
    assert_eq!(client_id("crush/0.9"), Some("crush"));
    assert_eq!(client_id("kimi"), Some("kimi"));
    assert_eq!(client_id("vibe"), Some("vibe"));
    assert_eq!(client_id("codex-mcp-client"), Some("codex"));
}

#[test]
fn the_word_mcp_alone_is_no_clients_name() {
    for raw in ["mcp", "MCP", "mcp-client", "", "crushing", "vibes", "kimi2"] {
        assert_eq!(client_id(raw), None, "{raw}");
    }
    assert_ne!(client_id("mcp"), Some("kimi"));
    assert_ne!(client_id("mcp"), Some("vibe"));
}

#[test]
fn the_new_clients_are_named_for_people() {
    assert_eq!(client_named("kimi"), "Kimi Code CLI");
    assert_eq!(client_named("openclaw-bundle-mcp"), "OpenClaw");
    assert_eq!(client_named("vibe"), "Mistral Vibe");
    assert_eq!(client_named("crush"), "Crush");
}

#[test]
fn a_client_that_names_itself_as_a_plugin_is_kept_unnamed() {
    for raw in ["plugin:x", "Plugin:X", "PLUGIN:kanban", "  plugin:x  "] {
        assert_eq!(client_said(raw), None, "{raw}");
    }
    assert_eq!(client_said("claude-code").as_deref(), Some("claude-code"));
    assert_eq!(client_said("my-plugin").as_deref(), Some("my-plugin"));
}

#[test]
fn the_mark_a_plugin_writes_under_is_recognised_as_a_plugins() {
    let via = through_plugin("kanban-board");

    assert_eq!(via, "plugin:kanban-board");
    assert!(from_a_plugin(&via));
    assert!(from_a_plugin("PLUGIN:kanban-board"));
    assert!(!from_a_plugin("claude-code"));
    assert!(!from_a_plugin("plug"));
    assert!(!from_a_plugin("plugin"));
    assert!(!from_a_plugin("é plugin:x"));
}
