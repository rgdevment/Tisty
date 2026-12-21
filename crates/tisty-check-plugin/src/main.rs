use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use jiff::Timestamp;
use serde::Serialize;
use tisty_plugin::api::SERVED;
use tisty_plugin::archive::{LIMITS, weighed};
use tisty_plugin::bridge::{FREE, LINKED, METHODS, NOT_YET, WINDOW_METHODS};
use tisty_plugin::calls;
use tisty_plugin::contributes::{Contributes, MAIN_ENTRY};
use tisty_plugin::create;
use tisty_plugin::manifest::Manifest;
use tisty_plugin::package::{LISTING, Package, REVIEW};
use tisty_plugin::permission::{self, Class};
use tisty_plugin::runs::Here;
use tisty_plugin::share::PROVIDER;
use tisty_plugin::trust::{Level, Roots, reviewed};
use tisty_plugin::{Admission, RESERVED_IDS, admit_on, frame, license, manifest};
use tisty_share_proto::identity::{Root, ShareKey};

#[derive(Clone, Copy, PartialEq, Eq)]
enum From {
    Community,
    Tisty,
}

const OFFICIAL: &str = "--official";
const RULES: &str = "--rules";
const CONTRACT: &str = "--contract";

// Stands for the plugin's own address, which only whoever serves it knows.
const OWN: &str = "{own}";

#[derive(Serialize)]
struct Told {
    id: String,
    version: String,
    license: String,
    /// What it weighs zipped, and the most it may.
    weight: u64,
    most: u64,
    permissions: Vec<Asked>,
    contributes: Contributes,
    entries: Vec<String>,
    /// Each file a page can be given, and what it comes with.
    headers: BTreeMap<String, BTreeMap<&'static str, String>>,
    methods: BTreeMap<&'static str, Vec<&'static str>>,
}

#[derive(Serialize)]
struct Asked {
    id: &'static str,
    required: bool,
    class: Class,
    not_yet: bool,
}

/// What a plugin is held to that can be told ahead of any one, for whoever checks one without this program.
#[derive(Serialize)]
struct Rules {
    api: String,
    permissions: Vec<Permitted>,
    methods: BTreeMap<&'static str, Vec<&'static str>>,
    licenses: Vec<String>,
    reserved: &'static [&'static str],
    seals: [&'static str; 2],
    limits: Limited,
    /// Sent with each file, and what each ending is served as; any other is under the empty one.
    headers: BTreeMap<&'static str, String>,
    kinds: BTreeMap<&'static str, String>,
}

#[derive(Serialize)]
struct Permitted {
    id: &'static str,
    class: Class,
    not_yet: bool,
}

#[derive(Serialize)]
struct Limited {
    packed_bytes: u64,
    total_bytes: u64,
    file_bytes: u64,
    files: usize,
    creates: usize,
    starts: usize,
    start_bytes: usize,
}

const KIND: &str = "Content-Type";

fn rules() -> Rules {
    let policy = frame::policy(OWN);
    let sent = |name: &str| BTreeMap::from(frame::headers(&policy, Path::new(name)));
    let mut headers = sent("");
    let other = headers.remove(KIND).unwrap_or_default();
    let mut kinds = BTreeMap::from([("", other)]);
    for ending in frame::ENDINGS {
        kinds.insert(
            *ending,
            sent(&format!("x.{ending}"))
                .remove(KIND)
                .unwrap_or_default(),
        );
    }
    let (major, minor) = SERVED[SERVED.len() - 1];
    Rules {
        api: format!("{major}.{minor}.0"),
        permissions: permission::TABLE
            .iter()
            .map(|one| Permitted {
                id: one.id,
                class: one.class,
                not_yet: NOT_YET.contains(&one.id),
            })
            .collect(),
        methods: methods(),
        licenses: license::all(),
        reserved: RESERVED_IDS,
        seals: [REVIEW, LISTING],
        limits: Limited {
            packed_bytes: LIMITS.packed_bytes,
            total_bytes: LIMITS.total_bytes,
            file_bytes: LIMITS.file_bytes,
            files: LIMITS.files,
            creates: create::MOST,
            starts: create::MOST_STARTS,
            start_bytes: create::LONGEST_START,
        },
        headers,
        kinds,
    }
}

fn gather(root: &Path, at: &Path, into: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let entries = std::fs::read_dir(at).map_err(|e| format!("{}: {e}", at.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let kind = entry.file_type().map_err(|e| format!("{name}: {e}"))?;
        if kind.is_symlink() {
            return Err(format!("{name} is a link, and a plugin carries only files"));
        }
        if kind.is_dir() {
            gather(root, &path, into)?;
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        into.insert(name, bytes);
    }
    Ok(())
}

// Judged as if Tisty had reviewed it, with a key made up here: whether a risky permission is worth a review is a
// person's call, and everything else is refused as it would be at install.
fn admitted(contents: &BTreeMap<String, Vec<u8>>, from: From) -> Result<Admission, String> {
    for seal in [REVIEW, LISTING] {
        if contents.contains_key(seal) {
            return Err(format!("the package carries {seal}, which only Tisty adds"));
        }
    }
    let bare = Package::from_contents(contents.clone()).map_err(|e| e.to_string())?;
    let said = manifest::read(bare.manifest()).map_err(|e| e.to_string())?;
    let level = match (from, RESERVED_IDS.contains(&said.id.as_str())) {
        (From::Community, false) => Level::Reviewed,
        (From::Tisty, true) => Level::ReviewedToChangeTisty,
        (From::Community, true) => {
            return Err(format!("the id {:?} belongs to a plugin of Tisty", said.id));
        }
        (From::Tisty, false) => {
            return Err(format!("the id {:?} is not one of Tisty's own", said.id));
        }
    };
    let (root, share) = (Root::from_bytes(&[1; 32]), ShareKey::from_bytes(&[2; 32]));
    let certificate = root.certify(&share.public(), Timestamp::UNIX_EPOCH);
    let seal = reviewed(&share, &certificate, level, &said, &bare)
        .ok_or("the package could not be sealed to be judged")?;
    let mut sealed = contents.clone();
    sealed.insert(
        REVIEW.to_owned(),
        serde_json::to_vec(&seal).map_err(|e| e.to_string())?,
    );
    let package = Package::from_contents(sealed).map_err(|e| e.to_string())?;
    let maker = root.person().shown();
    // Checked wherever it is, on a system it names.
    let here = Here {
        system: said.platforms.first().copied(),
        ..Here::now()
    };
    admit_on(
        &package,
        Roots {
            maker: &maker,
            directory: &maker,
        },
        &[],
        &here,
    )
    .map_err(|e| e.to_string())
}

// Every method a frame may call and the permissions that open it, the least of them first.
fn methods() -> BTreeMap<&'static str, Vec<&'static str>> {
    let bridged = METHODS.iter().map(|(name, method)| {
        let own = method.permission();
        // Any linked permission opens what the least of them does.
        let opens = if own == LINKED[0] {
            LINKED.to_vec()
        } else {
            vec![own]
        };
        (*name, opens)
    });
    let shown = WINDOW_METHODS.iter().map(|(name, own)| (*name, vec![*own]));
    let free = FREE.iter().map(|name| (*name, vec![]));
    bridged.chain(shown).chain(free).collect()
}

// The pages Tisty opens: those the manifest adds, and the one behind the window, which also shares and hears.
fn entries(said: &Manifest, contents: &BTreeMap<String, Vec<u8>>) -> Result<Vec<String>, String> {
    let asks = |id: &str| said.permissions.iter().any(|one| one.rule.id == id);
    let mut entries = said.contributes.entries();
    if asks(PROVIDER) || (asks("events.hear") && said.contributes.views.is_empty()) {
        entries.insert(MAIN_ENTRY);
    }
    match entries.iter().find(|one| !contents.contains_key(**one)) {
        Some(missing) => Err(format!("the package has no {missing}, which Tisty opens")),
        None => Ok(entries.into_iter().map(str::to_owned).collect()),
    }
}

fn told(built: &Path, from: From) -> Result<Told, String> {
    let mut contents = BTreeMap::new();
    gather(built, built, &mut contents)?;
    let weight = weighed(&contents, LIMITS).map_err(|e| e.to_string())?;
    let admission = admitted(&contents, from)?;
    let said = admission.manifest();
    let policy = frame::policy(OWN);
    Ok(Told {
        id: said.id.clone(),
        version: said.version.to_string(),
        license: said.license.clone(),
        weight,
        most: LIMITS.packed_bytes,
        permissions: said
            .permissions
            .iter()
            .map(|one| Asked {
                id: one.rule.id,
                required: one.required,
                class: one.rule.class,
                not_yet: NOT_YET.contains(&one.rule.id),
            })
            .collect(),
        entries: entries(said, &contents)?,
        contributes: said.contributes.clone(),
        headers: contents
            .keys()
            .filter(|path| path.split('/').all(frame::segment_well_formed))
            .map(|path| {
                let sent = frame::headers(&policy, Path::new(path));
                (path.clone(), sent.into_iter().collect())
            })
            .collect(),
        methods: methods(),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let judged = |built: &str, from| {
        told(Path::new(built), from)
            .and_then(|it| serde_json::to_string(&it).map_err(|e| e.to_string()))
    };
    let said = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [RULES] => serde_json::to_string_pretty(&rules()).map_err(|e| e.to_string()),
        [CONTRACT] => calls::contract::openrpc()
            .and_then(|it| serde_json::to_string_pretty(&it).map_err(|e| e.to_string())),
        [built] if built != OFFICIAL => judged(built, From::Community),
        [built, OFFICIAL] | [OFFICIAL, built] if built != OFFICIAL => judged(built, From::Tisty),
        _ => {
            eprintln!(
                "name the built package: tisty-check-plugin <folder> [{OFFICIAL}], {RULES} or {CONTRACT}"
            );
            return ExitCode::from(2);
        }
    };
    match said {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "main_test.rs"]
mod tests;
