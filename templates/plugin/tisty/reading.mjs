import { lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { join, relative } from "node:path";
import { deflateRawSync } from "node:zlib";
import { RULES } from "./rules.mjs";

// Each is only for what it adds to the window, and nothing is added without its own.
export const ADDS = { "ui.commands": "commands", "ui.views": "views", "ui.bars": "bars", "ui.blocks": "blocks", "settings.own": "settings" };

/** The one path of a file, whatever link or short name it was reached by. Some drives of memory have no native answer. */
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
// What a file of a zip takes beside its own bytes: two headers with its name in each, and one closing record.
const zipped = (name, bytes) => deflateRawSync(bytes).length + 76 + 2 * Buffer.byteLength(name);
const CLOSING = 22;

/** What can be told of a built package from Tisty's rules alone, in the words `tisty-check-plugin` tells it. */
export function read(built) {
  const refused = [];
  const names = filesIn(built);
  for (const name of names) {
    if (lstatSync(join(built, name)).isSymbolicLink()) refused.push(`${name} is a link, and a plugin carries only files`);
    if (RULES.seals.includes(name)) refused.push(`the package carries ${name}, which only Tisty adds`);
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
  if (RULES.reserved.includes(said.id)) refused.push(`the id "${said.id}" belongs to a plugin of Tisty`);

  const asks = new Set(said.permissions.map((one) => one.id));
  const known = new Map(RULES.permissions.map((one) => [one.id, one]));
  for (const id of asks) if (!known.has(id)) refused.push(`Tisty has no permission called "${id}"`);
  const contributes = { commands: [], views: [], bars: [], blocks: [], settings: [], ...said.contributes };
  const entries = new Set([
    ...(contributes.commands.length > 0 || asks.has("share.provider") || (asks.has("events.hear") && contributes.views.length === 0) ? [MAIN] : []),
    ...contributes.views.map((one) => one.entry),
    ...contributes.blocks.flatMap((one) => [one.entry, one.window, one.picture].filter(Boolean)),
  ]);
  for (const [id, kind] of Object.entries(ADDS)) {
    if (contributes[kind].length > 0 && !asks.has(id)) refused.push(`manifest.json contributes ${kind} and does not ask for ${id}`);
  }
  if ((said.bundles ?? []).length > 0 !== asks.has("libraries.bundled")) {
    refused.push("bundles and libraries.bundled go together: manifest.json has one without the other");
  }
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
      permissions: said.permissions.map(({ id, required }) => ({ id, required, class: known.get(id).class, not_yet: known.get(id).not_yet })),
      contributes,
      entries: [...entries].sort(),
      headers: Object.fromEntries(names.filter((name) => name.split("/").every((one) => SERVED.test(one))).map((name) => [name, headers(name)])),
      methods: RULES.methods,
    },
  };
}
