use super::*;
use crate::samples::{ED25519, SAMPLES, sample};

const SEAL: &str = "tisty.plugin.seal.v1";

fn read(sealed: &Sealed, by: &Key, about: &str) -> Result<serde_json::Value, Broken> {
    sealed.read(by, about)
}

#[test]
fn what_its_key_signed_is_read() {
    let said = read(sample("listed"), &SAMPLES.community, SEAL).unwrap();

    assert_eq!(said["id"], "kanban-board");
}

#[test]
fn with_no_signature_or_a_strange_one_nothing_is_read() {
    let whole = sample("listed");
    for signature in ["", "untrusted comment: nothing"] {
        let bare = Sealed {
            signature: signature.to_owned(),
            ..whole.clone()
        };

        assert_eq!(read(&bare, &SAMPLES.community, SEAL), Err(Broken::Unsigned));
    }
}

#[test]
fn a_good_ed25519_signature_is_always_refused() {
    let key = &SAMPLES.ed25519;
    for name in ED25519 {
        let sealed = sample(name);
        let taken = PublicKey::from_base64(&key.0)
            .unwrap()
            .verify(
                sealed.body.as_bytes(),
                &Signature::decode(&sealed.signature).unwrap(),
                false,
            )
            .is_ok();

        assert!(taken, "{name} is no good signature, so it proves nothing");
        for by in [key, &SAMPLES.community, &SAMPLES.roots.main] {
            let about = serde_json::from_str::<Heading>(&sealed.body).unwrap().about;
            assert_eq!(read(sealed, by, &about), Err(Broken::Unsigned), "{name}");
        }
    }
}

#[test]
fn only_an_slh_dsa_key_is_a_key() {
    let good = &SAMPLES.community;
    let marked = |kind: &[u8; 2]| {
        let mut bytes = STANDARD.decode(&good.0).unwrap();
        bytes[..2].copy_from_slice(kind);
        Key::new(STANDARD.encode(bytes))
    };

    assert!(good.print().is_some());
    assert_eq!(marked(b"SL").print(), good.print());
    for kind in [b"Ed", b"ED", b"Sl", b"sL", b"\0\0"] {
        assert_eq!(marked(kind).print(), None);
    }
    assert_eq!(SAMPLES.ed25519.print(), None);
    assert_eq!(Key::new(&good.0[..52]).print(), None);
    assert_eq!(Key::new("").print(), None);
}

#[test]
fn what_was_signed_for_one_thing_or_by_another_key_is_not_read() {
    assert_eq!(
        read(sample("index"), &SAMPLES.community, SEAL),
        Err(Broken::Another)
    );
    assert_eq!(
        read(sample("listed"), &SAMPLES.next, SEAL),
        Err(Broken::Unsigned)
    );
    assert_eq!(
        read(sample("not-its-own"), &SAMPLES.next, SEAL),
        Err(Broken::Another)
    );
}

#[test]
fn a_changed_byte_breaks_it() {
    let whole = sample("listed");
    let changed = Sealed {
        body: whole.body.replace("listed", "reviewed"),
        ..whole.clone()
    };

    assert_eq!(
        read(&changed, &SAMPLES.community, SEAL),
        Err(Broken::Unsigned)
    );
}

#[test]
fn a_signature_longer_than_any_is_not_looked_at() {
    let long = Sealed {
        signature: "a".repeat(LONGEST_SIGNATURE + 1),
        ..sample("listed").clone()
    };

    assert_eq!(
        read(&long, &SAMPLES.community, SEAL),
        Err(Broken::Unreadable)
    );
}
