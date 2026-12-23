//! What every system keeps of each window contract that needs no window: `windows/` and `macos/` run these with their own `Current`.

use std::collections::HashSet;
use std::io;
use std::path::Path;

use tisty_carrier::Secrets;

use crate::platform::{
    CommandReach, Distros, FileStamp, GlobalShortcut, Links, Notices, Pictures, PluginFrames, Shop,
    Updates,
};
use crate::quick_keys::Door;
use crate::shop::Shelf;
use crate::wiring::places::{DistroHome, Os};

#[allow(
    dead_code,
    reason = "macOS keeps its secrets in the real Keychain, which a test must not touch"
)]
pub fn secrets(kept: &dyn Secrets, elsewhere: &dyn Secrets) {
    let token = "1//refresh ñ ✓\nsecond line";
    assert_eq!(kept.read("google").unwrap(), None, "nothing is kept yet");
    kept.write("google", token).unwrap();
    assert_eq!(kept.read("google").unwrap().as_deref(), Some(token));
    kept.write("google", "other").unwrap();
    assert_eq!(kept.read("google").unwrap().as_deref(), Some("other"));
    assert_eq!(
        elsewhere.read("google").unwrap(),
        None,
        "another scope never sees it"
    );
    kept.forget("google").unwrap();
    kept.forget("google")
        .expect("forgetting what is not there is no failure");
    assert_eq!(kept.read("google").unwrap(), None);
}

#[allow(
    dead_code,
    reason = "Windows writes the registry under a fixed name, which a test must not touch"
)]
pub fn autostart(wake: impl Fn(bool) -> io::Result<()>, wakes: impl Fn() -> bool) {
    wake(false).expect("turning off what was not there is no failure");
    assert!(!wakes());
    wake(true).expect("turning on");
    assert!(wakes(), "what was turned on wakes");
    wake(true).expect("turning on twice is no failure");
    assert!(wakes());
    wake(false).expect("turning off");
    assert!(!wakes(), "what was turned off does not wake");
    wake(false).expect("turning off twice is no failure");
}

// A filesystem clock ticks in milliseconds, so two changes inside one tick may share a stamp.
fn tick() {
    std::thread::sleep(std::time::Duration::from_millis(50));
}

pub fn file_stamp(system: &impl FileStamp, room: &Path) {
    let stamp = |at: &Path| system.identity(at, &std::fs::metadata(at).unwrap());
    let one = room.join("one");
    let other = room.join("other");
    std::fs::write(&one, "first").unwrap();
    std::fs::write(&other, "first").unwrap();
    let first = stamp(&one);
    assert!(!first.is_empty(), "a stamp is never empty");
    assert_eq!(first, stamp(&one), "an untouched file keeps its stamp");
    assert_ne!(first, stamp(&other), "two files are two stamps");

    tick();
    std::fs::write(&one, "second, and longer").unwrap();
    let written = stamp(&one);
    assert_ne!(first, written, "every write changes the stamp");

    let moved = room.join("moved");
    tick();
    std::fs::rename(&one, &moved).unwrap();
    let renamed = stamp(&moved);
    assert_ne!(written, renamed, "every rename changes the stamp");

    tick();
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    std::fs::File::options()
        .write(true)
        .open(&moved)
        .unwrap()
        .set_modified(long_ago)
        .unwrap();
    let set_by_hand = stamp(&moved);
    let seen = HashSet::from([first, written, renamed, set_by_hand]);
    assert_eq!(seen.len(), 4, "setting dates by hand never goes back");
}

pub fn links<L: Links>(system: &L) {
    if let Some(app) = L::CALENDAR_APP {
        assert!(!app.is_empty(), "a calendar app has a name");
    }
    let nobody = "tisty-no-such-scheme";
    assert!(!system.handles(nobody), "nobody answers {nobody}");
}

pub fn distros<D: Distros>(system: &D, os: Os) {
    assert_eq!(D::OS, os);
    let registered = system.registered();
    let mut sorted = registered.clone();
    sorted.sort();
    assert_eq!(registered, sorted, "the distros come sorted");
    let names: HashSet<_> = registered.iter().map(|one| &one.name).collect();
    assert_eq!(names.len(), registered.len(), "each distro is listed once");
    for one in &registered {
        assert!(!one.name.is_empty() && !one.id.is_empty());
        assert!(
            !one.name.starts_with("docker-desktop"),
            "Docker's own distros hold no assistants"
        );
    }
    let running = system.running();
    assert!(
        running.iter().all(|name| names.contains(name)),
        "only a registered distro runs: {running:?}"
    );
    let home = DistroHome {
        root: "/".into(),
        home: "/".into(),
        linux: "/home/nobody".into(),
        uid: 1000,
    };
    assert!(
        !system.owned_by("tisty-no-such-distro", &home),
        "a distro that does not exist owns nothing"
    );
}

pub fn command_reach<C: CommandReach>(system: &C, room: &Path) {
    assert!(!C::CLI.is_empty(), "the command has a name");
    let exe = room.join("Tisty.app").join(C::CLI);
    assert_eq!(
        system.settled(&exe),
        exe,
        "a command that is not passing through stays where it is"
    );
    let at = system.resource(&exe, "skills");
    assert_eq!(at.file_name().and_then(|one| one.to_str()), Some("skills"));
    if let Some(alias) = system.aliased() {
        assert!(alias.exists(), "an alias that is offered is there");
    }
}

pub fn pictures(system: &impl Pictures, room: &Path) {
    let source = room.join("wide.png");
    std::fs::write(&source, tiny_png(8, 4)).unwrap();

    let whole = room.join("whole.jpg");
    assert!(
        system.written(&source, &whole, 0.8, None),
        "a picture is written"
    );
    assert_eq!(
        size_of_jpeg(&whole),
        Some((8, 4)),
        "kept whole when no limit asks"
    );

    let smaller = room.join("smaller.jpg");
    assert!(system.written(&source, &smaller, 0.8, Some(4)));
    let (wide, high) = size_of_jpeg(&smaller).expect("a smaller picture is a JPEG");
    assert!(
        wide.max(high) <= 4 && wide > high,
        "the longest side comes down to the limit and the shape is kept: {wide}x{high}"
    );

    let none = room.join("none.jpg");
    assert!(
        !system.written(&room.join("missing.png"), &none, 0.8, None),
        "a picture that is not there is not written"
    );
    let broken = room.join("broken.png");
    std::fs::write(&broken, b"not a picture").unwrap();
    assert!(!system.written(&broken, &none, 0.8, None));
    assert!(!none.exists(), "a failed write leaves no file");

    let plain = room.join("plain.png");
    std::fs::write(&plain, tiny_png(1, 1)).unwrap();
    assert_eq!(
        system.as_seen(plain.clone(), &room.join("cache")),
        Some(plain),
        "what the page draws by itself is shown as it is"
    );
}

pub fn global_shortcut<G: GlobalShortcut>(system: &G) {
    let task = system.offered(Door::Task);
    let idea = system.offered(Door::Idea);
    assert!(
        !task.is_empty() && !idea.is_empty(),
        "each door offers some"
    );
    assert_eq!(
        task.iter().any(|(name, _)| *name == "Ctrl+Alt+Space"),
        G::OFFERS_ALT_SPACE,
        "Ctrl+Alt+Space is offered exactly when the system says so"
    );
    let all: Vec<_> = task.iter().chain(&idea).collect();
    let names: HashSet<_> = all.iter().map(|(name, _)| *name).collect();
    let combos: HashSet<_> = all.iter().map(|(_, combo)| combo.id()).collect();
    assert_eq!(names.len(), all.len(), "no name is offered twice");
    assert_eq!(
        combos.len(),
        all.len(),
        "the two doors never share a combination"
    );
}

pub fn notices<N: Notices>() {
    assert!(N::MOST > 0, "the system keeps at least one reminder");
    if let Some(page) = N::PAGE {
        assert!(!page.is_empty(), "a settings page has an address");
    }
}

pub fn updates(system: &impl Updates) {
    assert_eq!(system.replaceable(), system.replaceable());
    assert_eq!(system.translated(), system.translated());
    assert!(
        !system.mounted(None),
        "a copy whose place is unknown is not on a disk image"
    );
    assert!(!system.mounted(Some(Path::new("/home/someone/Tisty"))));
}

pub fn shop(system: &impl Shop) {
    assert_eq!(system.sold(), system.sold());
    if !system.sold() {
        assert!(
            !matches!(system.settled(), Some(Shelf::Landed(_))),
            "a copy the Store did not sell never has an update landed"
        );
    }
}

fn size_of_jpeg(at: &Path) -> Option<(u32, u32)> {
    let bytes = std::fs::read(at).ok()?;
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut one = 2;
    while one + 9 < bytes.len() {
        if bytes[one] != 0xFF {
            return None;
        }
        let marker = bytes[one + 1];
        let length = usize::from(bytes[one + 2]) << 8 | usize::from(bytes[one + 3]);
        if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            let high = u32::from(bytes[one + 5]) << 8 | u32::from(bytes[one + 6]);
            let wide = u32::from(bytes[one + 7]) << 8 | u32::from(bytes[one + 8]);
            return Some((wide, high));
        }
        one += 2 + length;
    }
    None
}

fn tiny_png(wide: u32, high: u32) -> Vec<u8> {
    let mut raw = Vec::new();
    for _ in 0..high {
        raw.push(0);
        raw.extend(std::iter::repeat_n(0x80u8, wide as usize * 3));
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    let mut zlib = vec![0x78, 0x01, 0x01];
    let length = u16::try_from(raw.len()).unwrap();
    zlib.extend(length.to_le_bytes());
    zlib.extend((!length).to_le_bytes());
    zlib.extend(&raw);
    zlib.extend(((b << 16) | a).to_be_bytes());

    let mut header = Vec::new();
    header.extend(wide.to_be_bytes());
    header.extend(high.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    for (kind, body) in [(b"IHDR", header), (b"IDAT", zlib), (b"IEND", Vec::new())] {
        png.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
        let mut checked = kind.to_vec();
        checked.extend(&body);
        png.extend(&checked);
        png.extend(crc32(&checked).to_be_bytes());
    }
    png
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

// Each plugin's policy names the scheme where the engine serves it, and only under that plugin's own path.
pub fn plugin_frames(frames: &dyn PluginFrames) {
    let scheme = crate::plugin_frame::SCHEME;
    let origin = frames.scheme_origin(scheme);
    assert!(
        origin == format!("http://{scheme}.localhost") || origin == format!("{scheme}://localhost"),
        "{origin} is neither form Tauri serves a scheme at"
    );
    assert!(
        crate::plugin_frame::policy(&origin, "demo")
            .contains(&format!("script-src {origin}/demo/ "))
    );
}
