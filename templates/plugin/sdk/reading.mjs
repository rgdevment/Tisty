import { lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { join, relative } from "node:path";
import { deflateRawSync } from "node:zlib";
import { RULES } from "./rules.mjs";

export const ADDS = { "ui.commands": "commands", "ui.views": "views", "ui.bars": "bars", "ui.blocks": "blocks", "ui.capture": "captures", "ui.trees": "trees", "settings.own": "settings", "ui.cards": "cards" };

export const added = (contributes, kind) => contributes[kind] ?? [];

export function real(path) {
  try {
    return realpathSync.native(path);
  } catch {
    return realpathSync(path);
  }
}

export const filesIn = (root) =>
  readdirSync(root, { recursive: true, withFileTypes: true })
    .filter((one) => !one.isDirectory())
    .map((one) => relative(root, join(one.parentPath, one.name)).replaceAll("\\", "/"))
    .sort();

const SERVED = /^[A-Za-z0-9_-][A-Za-z0-9_.-]*$/;
const MAIN = "index.html";
const zipped = (name, bytes) => deflateRawSync(bytes).length + 76 + 2 * Buffer.byteLength(name);
const CLOSING = 22;

// From when, never until when: every later Tisty with the same major number runs it.
const FIRST = /^>=\s*\d+(?:\.\d+(?:\.\d+(?:-[\dA-Za-z.-]+)?)?)?$/;
const STARTS = /^starts\/[a-z][a-z0-9-]*\.[a-z][a-z0-9-]*$/;
const TONGUES = ["es", "en", "fr"];

const TOLD_APART = ["list", "folder", "root", "event", "kind"];

// Which reasons have no words in a language Tisty speaks: English is the manifest's own.
function unsaid(permissions, locales) {
  const lacking = TONGUES.filter((one) => one !== "en").map((tongue) => {
    const said = locales[tongue]?.permissions ?? {};
    const names = permissions.flatMap((one) => {
      const by = TOLD_APART.find((field) => one[field] !== undefined);
      const apart = by ? `${one.id} ${by}:${one[by]}` : one.id;
      const once = permissions.filter(({ id }) => id === one.id).length < 2;
      if (Object.hasOwn(said, apart) || (once && Object.hasOwn(said, one.id))) return [];
      return [once ? one.id : apart];
    });
    return [tongue, names];
  });
  return Object.fromEntries(lacking.filter(([, names]) => names.length > 0));
}

function localesIn(bytes, refused) {
  const found = TONGUES.filter((one) => bytes.has(`locales/${one}.json`)).map((tongue) => {
    try {
      const said = JSON.parse(bytes.get(`locales/${tongue}.json`).toString("utf8"));
      if (said !== null && typeof said === "object") return [tongue, said];
    } catch {}
    refused.push(`locales/${tongue}.json is not the JSON Tisty reads`);
    return [tongue, {}];
  });
  return Object.fromEntries(found);
}

function unstartable(contributes, bytes, limits) {
  const wrong = [];
  const creates = added(contributes, "create");
  if (creates.length > limits.creates) wrong.push(`manifest.json contributes ${creates.length} create, over the ${limits.creates} it may`);
  for (const { id, language, starts = [] } of creates) {
    if (!contributes.blocks.some((one) => one.language === language)) wrong.push(`create ${id} writes ${language}, a block manifest.json does not declare`);
    if (starts.length === 0) wrong.push(`create ${id} has nothing to start from`);
    if (starts.length > limits.starts) wrong.push(`create ${id} has ${starts.length} starts, over the ${limits.starts} it may`);
    for (const { source } of starts) {
      if (!STARTS.test(source)) {
        wrong.push(`${source} is not a file right under starts/`);
        continue;
      }
      if (!bytes.has(source)) wrong.push(`the package has no ${source}, which create ${id} starts from`);
      for (const name of [source, ...TONGUES.map((one) => source.replace(".", `.${one}.`))]) {
        const said = bytes.get(name);
        if (!said) continue;
        if (said.length > limits.start_bytes) wrong.push(`${name} is over ${limits.start_bytes} bytes`);
        if (said.toString("utf8").trim() === "") wrong.push(`${name} is empty`);
      }
    }
  }
  return wrong;
}

/// Whether the id is one this plugin may have: Tisty keeps some for its own, which take no other.
export function misnamed(id, official = false) {
  const own = RULES.reserved.includes(id) || id.startsWith(RULES.reserved_prefix);
  if (own === official) return [];
  return [own ? `the id "${id}" belongs to a plugin of Tisty` : `the id "${id}" is not one of Tisty's own`];
}

export function read(built) {
  const refused = [];
  const names = filesIn(built);
  for (const name of names) {
    if (lstatSync(join(built, name)).isSymbolicLink()) refused.push(`${name} is a link, and a plugin carries only files`);
  }
  if (refused.length > 0) return { refused };
  const { limits } = RULES;
  const bytes = new Map(names.map((name) => [name, readFileSync(join(built, name))]));
  const total = [...bytes.values()].reduce((sum, one) => sum + one.length, 0);
  const weight = CLOSING + [...bytes].reduce((sum, [name, one]) => sum + zipped(name, one), 0);
  const said = JSON.parse(bytes.get("manifest.json").toString("utf8"));
  if (weight > limits.packed_bytes) refused.push(`the package weighs ${weight} bytes zipped, over the ${limits.packed_bytes} it may`);
  if (total > limits.total_bytes) refused.push(`the package holds ${total} bytes, over the ${limits.total_bytes} it may`);
  if (names.length > limits.files) refused.push(`the package has ${names.length} files, over the ${limits.files} it may`);
  for (const [name, one] of bytes) if (one.length > limits.file_bytes) refused.push(`${name} is over ${limits.file_bytes} bytes`);

  if (!FIRST.test(said.tisty)) refused.push(`manifest.json says "${said.tisty}" as its tisty, and it says only the first Tisty the plugin runs on, as ">=1.60.0"`);

  const asks = new Set(said.permissions.map((one) => one.id));
  const known = new Map(RULES.permissions.map((one) => [one.id, one]));
  for (const id of asks) if (!known.has(id)) refused.push(`this version of Tisty offers no permission called "${id}"`);
  const contributes = { commands: [], views: [], bars: [], blocks: [], settings: [], ...said.contributes };
  const entries = new Set([
    ...(contributes.commands.length > 0 || added(contributes, "captures").length > 0 || added(contributes, "trees").length > 0 || said.awake || asks.has("share.provider") || (asks.has("events.hear") && contributes.views.length === 0) ? [MAIN] : []),
    ...contributes.views.map((one) => one.entry),
    ...added(contributes, "sheets").map((one) => one.entry),
    ...added(contributes, "cards").map((one) => one.entry),
    ...contributes.blocks.flatMap((one) => [one.entry, one.window, one.picture].filter(Boolean)),
  ]);
  for (const [id, kind] of Object.entries(ADDS)) {
    if (added(contributes, kind).length > 0 && !asks.has(id)) refused.push(`manifest.json contributes ${kind} and does not ask for ${id}`);
  }
  for (const { language } of contributes.blocks) {
    if (language !== "mermaid" && !String(language).startsWith(`${said.id}:`)) refused.push(`manifest.json draws the blocks "${language}", and a plugin draws those of its own id, a colon and a name, as "${said.id}:board"`);
  }
  for (const one of said.uses ?? []) {
    const fence = RULES.libraries[one];
    if (fence === undefined) refused.push(`Tisty brings no library called "${one}"`);
    else if (fence && !contributes.blocks.some(({ language }) => language === fence)) refused.push(`Tisty lends ${one} only to a plugin that draws its ${fence} blocks: carry your own copy, under bundles`);
  }
  for (const { kind } of added(contributes, "sheets")) {
    const id = kind.startsWith(`${said.id}/`) ? "ui.sheets" : "ui.sheets-others";
    if (!said.permissions.some((one) => one.id === id && one.kind === kind)) refused.push(`manifest.json shows ${kind} and does not ask for ${id} with that kind`);
  }
  for (const { id, root } of added(contributes, "cards")) {
    if (!said.permissions.some((one) => one.id === "docs.read" && one.folder === undefined && (one.root ?? root) === root)) refused.push(`card ${id} stands in a folder the plugin does not ask to read`);
  }
  if ((said.bundles ?? []).length > 0 !== asks.has("libraries.bundled")) {
    refused.push("bundles and libraries.bundled go together: manifest.json has one without the other");
  }
  const locales = localesIn(bytes, refused);
  refused.push(...unstartable(contributes, bytes, limits));
  for (const entry of entries) if (!bytes.has(entry)) refused.push(`the package has no ${entry}, which Tisty opens`);
  if (refused.length > 0) return { refused };

  const ending = (name) => (name.includes(".") ? name.slice(name.lastIndexOf(".") + 1).toLowerCase() : "");
  const headers = (name) => ({ ...RULES.headers, "Content-Type": RULES.kinds[ending(name)] ?? RULES.kinds[""] });
  return {
    told: {
      id: said.id,
      version: said.version,
      license: said.license,
      weight,
      most: limits.packed_bytes,
      permissions: said.permissions.map(({ id, required }) => ({ id, required, class: known.get(id).class })),
      unsaid: unsaid(said.permissions, locales),
      contributes,
      entries: [...entries].sort(),
      headers: Object.fromEntries(names.filter((name) => name.split("/").every((one) => SERVED.test(one))).map((name) => [name, headers(name)])),
      methods: RULES.methods,
      also: RULES.also,
      may: RULES.may,
    },
  };
}
