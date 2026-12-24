use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use serde::Serialize;
use serde_json::{Map, Value};
use tisty_plugin::api;
use tisty_plugin::archive::{LIMITS, weighed};
use tisty_plugin::bridge::{FREE, LINKED, METHODS, WINDOW_METHODS, served};
use tisty_plugin::calls;
use tisty_plugin::calls::Refused;
use tisty_plugin::calls::trees;
use tisty_plugin::classified;
use tisty_plugin::contributes::{Contributes, MAIN_ENTRY};
use tisty_plugin::create;
use tisty_plugin::going::{CALLS, Going, IN_MANIFEST, PERMISSIONS};
use tisty_plugin::libraries::SHARED;
use tisty_plugin::locale;
use tisty_plugin::manifest::Manifest;
use tisty_plugin::package::Package;
use tisty_plugin::permission::{self, Class};
use tisty_plugin::runs::Here;
use tisty_plugin::sheets;
use tisty_plugin::trust::Provenance;
use tisty_plugin::{
    Admission, RESERVED_IDS, RESERVED_PREFIX, admit_on, frame, license, manifest, reserved,
};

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
    /// The permissions whose reason has no words in a language Tisty speaks, by that language.
    unsaid: BTreeMap<&'static str, Vec<String>>,
    contributes: Contributes,
    entries: Vec<String>,
    /// Each file a page can be given, and what it comes with.
    headers: BTreeMap<String, BTreeMap<&'static str, String>>,
    methods: BTreeMap<&'static str, Vec<&'static str>>,
    also: BTreeMap<String, Vec<String>>,
    may: BTreeMap<String, Vec<String>>,
}

#[derive(Serialize)]
struct Asked {
    id: &'static str,
    required: bool,
    class: Class,
}

/// What a plugin is held to that can be told ahead of any one, for whoever checks one without this program.
#[derive(Serialize)]
struct Rules {
    api: String,
    /// The first Tisty that serves each version of the API.
    since: BTreeMap<String, String>,
    permissions: Vec<Permitted>,
    methods: BTreeMap<&'static str, Vec<&'static str>>,
    /// The permissions a call asks for on top of any that opens it.
    also: BTreeMap<String, Vec<String>>,
    /// The permissions only part of a call asks for: whoever leaves that part alone goes without them.
    may: BTreeMap<String, Vec<String>>,
    /// What Tisty holds each call to besides its permission.
    calls: BTreeMap<String, Held>,
    manifest: Shape,
    /// What a plugin may be filed under in this Tisty. It grows with no new version of the API.
    categories: &'static [&'static str],
    deprecated: Deprecated,
    refusals: BTreeMap<&'static str, i32>,
    licenses: Vec<String>,
    reserved: &'static [&'static str],
    reserved_prefix: &'static str,
    /// Each library Tisty lends, and the blocks a plugin draws to be lent it.
    libraries: BTreeMap<&'static str, Option<&'static str>>,
    limits: Limited,
    /// Sent with each file, and what each ending is served as; any other is under the empty one.
    headers: BTreeMap<&'static str, String>,
    kinds: BTreeMap<&'static str, String>,
}

#[derive(Serialize)]
struct Held {
    limits: Value,
    /// The least and the most of each argument that has them, by where it is: `changes[].path`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    arguments: BTreeMap<String, Map<String, Value>>,
    refusals: Vec<String>,
}

/// What a manifest may say, for whoever writes one: how much of each thing, and the names Tisty draws.
#[derive(Serialize)]
struct Shape {
    limits: Value,
    icons: Value,
    folder_icons: Value,
    folder_hues: Value,
}

/// What the next major version lets go of, since when, and what to use instead.
#[derive(Serialize)]
struct Deprecated {
    calls: BTreeMap<&'static str, Going>,
    permissions: BTreeMap<&'static str, Going>,
}

impl Deprecated {
    fn of(calls: &[Going], in_manifest: &[(&str, Going)]) -> Self {
        Self {
            calls: calls.iter().map(|one| (one.name, *one)).collect(),
            permissions: in_manifest
                .iter()
                .filter(|(of, _)| *of == PERMISSIONS)
                .map(|(_, one)| (one.name, *one))
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Permitted {
    id: &'static str,
    class: Class,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    optional_only: bool,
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
    tree_rows: usize,
    tree_levels: usize,
    tree_bytes: usize,
    tree_calls_a_second: usize,
}

const KIND: &str = "Content-Type";

fn rules() -> Result<Rules, String> {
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
    let contract = calls::contract::openrpc()?;
    Ok(Rules {
        api: api::newest().to_string(),
        since: api::SINCE
            .iter()
            .map(|((major, minor), tisty)| (format!("{major}.{minor}"), tisty.to_string()))
            .collect(),
        permissions: permission::TABLE
            .iter()
            .filter(|one| served(one.id))
            .map(|one| Permitted {
                id: one.id,
                class: one.class,
                optional_only: one.optional_only,
            })
            .collect(),
        methods: methods(),
        also: also()?,
        may: may()?,
        calls: calls_held(&contract),
        manifest: shape(&contract),
        categories: &classified::CATEGORIES,
        deprecated: Deprecated::of(CALLS, IN_MANIFEST),
        refusals: Refused::ALL
            .iter()
            .map(|one| (one.word(), one.number()))
            .collect(),
        licenses: license::all(),
        reserved: RESERVED_IDS,
        reserved_prefix: RESERVED_PREFIX,
        libraries: SHARED.iter().map(|one| (one.named, one.fence)).collect(),
        limits: Limited {
            packed_bytes: LIMITS.packed_bytes,
            total_bytes: LIMITS.total_bytes,
            file_bytes: LIMITS.file_bytes,
            files: LIMITS.files,
            creates: create::MOST,
            starts: create::MOST_STARTS,
            start_bytes: create::LONGEST_START,
            tree_rows: trees::MOST_ROWS,
            tree_levels: trees::MOST_LEVELS,
            tree_bytes: trees::MOST_BYTES,
            tree_calls_a_second: trees::MOST_IN_A_SECOND,
        },
        headers,
        kinds,
    })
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

fn admitted(contents: &BTreeMap<String, Vec<u8>>, from: From) -> Result<Admission, String> {
    let package = Package::from_contents(contents.clone()).map_err(|e| e.to_string())?;
    let said = manifest::read(package.manifest()).map_err(|e| e.to_string())?;
    let as_if = match (from, reserved(&said.id)) {
        (From::Community, false) => Provenance::Reviewed,
        (From::Tisty, true) => Provenance::ReviewedToChangeTisty,
        (From::Community, true) => {
            return Err(format!("the id {:?} belongs to a plugin of Tisty", said.id));
        }
        (From::Tisty, false) => {
            return Err(format!("the id {:?} is not one of Tisty's own", said.id));
        }
    };
    // Checked wherever it is, on a system it names.
    let here = Here {
        system: said.platforms.first().copied(),
        ..Here::now()
    };
    admit_on(&package, as_if, &here).map_err(|e| e.to_string())
}

// Every method a frame may call and the permissions that open it, the least of them first.
fn methods() -> BTreeMap<&'static str, Vec<&'static str>> {
    let bridged = METHODS.iter().map(|(name, method)| {
        let own = method.permission();
        // Any linked permission opens what the least of them does.
        let opens = match own == LINKED[0] {
            true => LINKED.to_vec(),
            false => std::iter::once(own).chain(method.beside()).collect(),
        };
        (*name, opens)
    });
    let shown = WINDOW_METHODS.iter().map(|(name, own)| match *own {
        sheets::OWN => (*name, vec![sheets::OWN, sheets::OTHERS]),
        own => (*name, vec![own]),
    });
    let free = FREE.iter().map(|name| (*name, vec![]));
    bridged.chain(shown).chain(free).collect()
}

// The pages Tisty opens: those the manifest adds, and the one behind the window, which also shares and hears.
fn entries(said: &Manifest, contents: &BTreeMap<String, Vec<u8>>) -> Result<Vec<String>, String> {
    let asks = |id: &str| said.permissions.iter().any(|one| one.rule.id == id);
    let mut entries = said.entries();
    if asks("events.hear") && said.contributes.views.is_empty() {
        entries.insert(MAIN_ENTRY);
    }
    match entries.iter().find(|one| !contents.contains_key(**one)) {
        Some(missing) => Err(format!("the package has no {missing}, which Tisty opens")),
        None => Ok(entries.into_iter().map(str::to_owned).collect()),
    }
}

fn ids(said: &Value) -> Vec<String> {
    let each = said.as_array().into_iter().flatten();
    each.filter_map(|one| one["id"].as_str().map(str::to_owned))
        .collect()
}

fn also() -> Result<BTreeMap<String, Vec<String>>, String> {
    beside(|permissions| {
        let mut more = ids(&permissions["also"]);
        if permissions["needs"] == "all" {
            more.extend(ids(&permissions["of"]).into_iter().skip(1));
        }
        more
    })
}

fn may() -> Result<BTreeMap<String, Vec<String>>, String> {
    beside(|permissions| ids(&permissions["may"]))
}

const BOUNDS: &[&str] = &[
    "maxItems",
    "maxLength",
    "maximum",
    "minItems",
    "minLength",
    "minimum",
];
const DEEPEST: usize = 4;

fn calls_held(contract: &Value) -> BTreeMap<String, Held> {
    let each = contract["methods"].as_array().into_iter().flatten();
    each.filter_map(|method| {
        let mut arguments = BTreeMap::new();
        for one in method["params"].as_array().into_iter().flatten() {
            let name = one["name"].as_str().unwrap_or_default();
            bounded(contract, &one["schema"], name, DEEPEST, &mut arguments);
        }
        let refusals = method["x-tisty-errors"].as_object();
        Some((
            method["name"].as_str()?.to_owned(),
            Held {
                limits: method["x-tisty-limits"].clone(),
                arguments,
                refusals: refusals.into_iter().flat_map(Map::keys).cloned().collect(),
            },
        ))
    })
    .collect()
}

// A row of the sidebar holds rows, so how deep it looks has an end.
fn bounded(
    contract: &Value,
    schema: &Value,
    at: &str,
    left: usize,
    into: &mut BTreeMap<String, Map<String, Value>>,
) {
    if left == 0 {
        return;
    }
    let named = schema["$ref"].as_str().and_then(|it| it.rsplit('/').next());
    let schema = named.map_or(schema, |name| &contract["components"]["schemas"][name]);
    for bound in BOUNDS {
        if let Some(most) = schema.get(bound) {
            into.entry(at.to_owned())
                .or_default()
                .insert((*bound).to_owned(), most.clone());
        }
    }
    if schema["items"].is_object() {
        bounded(contract, &schema["items"], &format!("{at}[]"), left, into);
    }
    for (name, one) in schema["properties"].as_object().into_iter().flatten() {
        bounded(contract, one, &format!("{at}.{name}"), left - 1, into);
    }
    for union in ["anyOf", "oneOf"] {
        for one in schema[union].as_array().into_iter().flatten() {
            bounded(contract, one, at, left, into);
        }
    }
}

fn shape(contract: &Value) -> Shape {
    let said = &contract["x-tisty-manifest"];
    Shape {
        limits: said["limits"].clone(),
        icons: said["words"]["icons"].clone(),
        folder_icons: said["words"]["folderIcons"].clone(),
        folder_hues: said["words"]["folderHues"].clone(),
    }
}

fn beside(more: impl Fn(&Value) -> Vec<String>) -> Result<BTreeMap<String, Vec<String>>, String> {
    let contract = calls::contract::openrpc()?;
    let each = contract["methods"].as_array().into_iter().flatten();
    Ok(each
        .filter_map(|method| {
            let more = more(&method["x-tisty-permissions"]);
            let name = method["name"].as_str().filter(|_| !more.is_empty())?;
            Some((name.to_owned(), more))
        })
        .collect())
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
            })
            .collect(),
        unsaid: locale::unsaid(said, admission.locales()),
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
        also: also()?,
        may: may()?,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let judged = |built: &str, from| {
        told(Path::new(built), from)
            .and_then(|it| serde_json::to_string(&it).map_err(|e| e.to_string()))
    };
    let said = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [RULES] => {
            rules().and_then(|it| serde_json::to_string_pretty(&it).map_err(|e| e.to_string()))
        }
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
