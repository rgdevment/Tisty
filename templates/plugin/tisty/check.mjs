import { spawn, spawnSync } from "node:child_process";
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateRawSync } from "node:zlib";
import { amissIn, sourcesOf, unsaid } from "./deps.mjs";
import { opened } from "./pages.mjs";
import { RULES } from "./rules.mjs";

const HERE = fileURLToPath(new URL(".", import.meta.url));

// The one structure every plugin's repository has. guide.md is only for one that asks for mcp.guide.
const FILES = ["manifest.json", "package.json", "package-lock.json", "src/index.ts", "LICENSE", "README.md"];
const FOLDERS = ["src", "locales", "tests"];

export function misplaced(folder) {
  const is = (name, kind) => existsSync(join(folder, name)) && statSync(join(folder, name))[kind]();
  const holds = (name, ending) =>
    is(name, "isDirectory") && readdirSync(join(folder, name), { recursive: true }).some((one) => ending.test(one));
  return [
    ...FILES.filter((name) => !is(name, "isFile")).map((name) => `${name} is missing`),
    ...FOLDERS.filter((name) => !is(name, "isDirectory")).map((name) => `${name}/ is missing`),
    ...(is("tests", "isDirectory") && !holds("tests", /\.test\.[cm]?[jt]sx?$/) ? ["tests/ has no *.test.ts"] : []),
    ...(is("locales", "isDirectory") && !holds("locales", /^en\.json$/)
      ? ["locales/ has no en.json, the language Tisty falls back to"]
      : []),
  ];
}

// The two files that say what the plugin is, which npm and Tisty read apart.
export function atOdds(manifest, npm) {
  const wrong = ["version", "license"]
    .filter((field) => manifest[field] !== npm[field])
    .map((field) => `manifest.json says the ${field} is ${manifest[field]}, and package.json ${npm[field]}`);
  for (const script of ["build", "test"]) {
    if (!npm.scripts?.[script]) wrong.push(`package.json has no ${script} script`);
  }
  return wrong;
}

const QUOTED = /(["'`])([a-z]+(?:\.[a-z]+)+)\1/g;

/** The methods of Tisty's a built package names, whichever quotes its build left. */
export const named = (codes, methods) =>
  new Set(codes.flatMap((code) => [...code.matchAll(QUOTED)].map(([, , name]) => name)).filter((name) => Object.hasOwn(methods, name)));

// Each is only for what it adds to the window, and nothing is added without its own.
const ADDS = { "ui.commands": "commands", "ui.views": "views", "ui.bars": "bars", "ui.blocks": "blocks", "ui.capture": "captures", "settings.own": "settings" };
// Tisty leaves out of what it tells a kind that came later, when a plugin adds none.
const added = (contributes, kind) => contributes[kind] ?? [];
// Reading links names tasks and documents only within these two, so they are used with no call of their own.
const REACHES = ["tasks.read", "docs.read"];
const LINKS = "links.read";

/** What the package calls against what its manifest asks for, both ways. */
export function unmatched(told, calls) {
  const asked = new Set(told.permissions.map((one) => one.id));
  const wrong = [];
  for (const name of calls) {
    const opens = told.methods[name];
    if (!opens.some((one) => asked.has(one))) {
      wrong.push(`the package calls ${name} and manifest.json does not ask for ${opens.join(" or ")}: ask for it, with its why, or take the call out`);
    }
  }
  for (const { id, not_yet: notYet } of told.permissions) {
    const spare = (why) => wrong.push(`manifest.json asks for ${id} and ${why}`);
    const kind = ADDS[id];
    const own = Object.keys(told.methods).filter((name) => told.methods[name][0] === id);
    if (notYet) spare("this Tisty opens nothing with it yet: take it out until it does");
    else if (kind && added(told.contributes, kind).length === 0) spare(`contributes no ${kind}: add one to contributes, or take the permission out`);
    else if (id === "docs.locked" && !asked.has("docs.read")) spare("not for docs.read, which it widens: ask for both, or for neither");
    else if (own.length > 0 && (!kind || id === "settings.own") && !own.some((name) => calls.has(name))) {
      if (REACHES.includes(id) && asked.has(LINKS)) continue;
      spare(`the package calls none of ${own.join(", ")}: call one, or take the permission out`);
    }
  }
  return wrong;
}

// Windows finds npm only through its shell; the arguments are this script's own, so one line is safe to hand it.
const run = (cwd, command, args) => {
  console.log(`   ${[command, ...args].join(" ")}`);
  const said =
    process.platform === "win32"
      ? spawnSync([command, ...args].join(" "), { cwd, stdio: "inherit", shell: true })
      : spawnSync(command, args, { cwd, stdio: "inherit" });
  return said.status === 0;
};

/** Builds with package/ out of the way, so an old one never stands for what this build leaves; it comes back if none is left. */
export function rebuilt(folder, build) {
  const [built, before] = [join(folder, "package"), join(folder, "package.before")];
  rmSync(before, { recursive: true, force: true });
  if (existsSync(built)) renameSync(built, before);
  const done = build();
  const left = existsSync(join(built, "manifest.json"));
  if (!left && existsSync(before)) {
    rmSync(built, { recursive: true, force: true });
    renameSync(before, built);
  }
  rmSync(before, { recursive: true, force: true });
  return { done, left };
}

/** Asks `tisty-check-plugin`, which is Tisty's own reading of a package and refuses what installing it would. */
export const judgedBy = (command, args = [], cwd = undefined) => (built) =>
  new Promise((done, failed) => {
    const asked = spawn(command, [...args, built], { cwd });
    const [out, err] = [[], []];
    asked.stdout.on("data", (one) => out.push(one));
    asked.stderr.on("data", (one) => err.push(one));
    asked.on("error", failed);
    asked.on("close", (code) => {
      const text = (all) => Buffer.concat(all).toString("utf8").trim();
      done(code === 0 ? { told: JSON.parse(text(out)) } : { refused: [text(err)] });
    });
  });

const filesIn = (root) =>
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
    ...(contributes.commands.length > 0 || added(contributes, "captures").length > 0 || asks.has("share.provider") || (asks.has("events.hear") && contributes.views.length === 0) ? [MAIN] : []),
    ...contributes.views.map((one) => one.entry),
    ...contributes.blocks.flatMap((one) => [one.entry, one.window, one.picture].filter(Boolean)),
  ]);
  for (const [id, kind] of Object.entries(ADDS)) {
    if (added(contributes, kind).length > 0 && !asks.has(id)) refused.push(`manifest.json contributes ${kind} and does not ask for ${id}`);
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

/** The manifest held to its type in Tisty's API: every field it must have, and none it does not know. */
export function untyped(folder, manifest) {
  let compiler;
  try {
    compiler = join(dirname(createRequire(join(resolve(folder), "package.json")).resolve("typescript/package.json")), "bin", "tsc");
  } catch {
    return ["typescript is not among its devDependencies, and manifest.json is read with it"];
  }
  const at = join(folder, "node_modules", ".tisty");
  mkdirSync(at, { recursive: true });
  const types = relative(at, join(HERE, "api")).replaceAll("\\", "/");
  writeFileSync(
    join(at, "manifest.ts"),
    `import type { PluginManifest } from ${JSON.stringify(types)};\nexport const manifest: PluginManifest = ${JSON.stringify(manifest, null, 2)};\n`,
  );
  const compilerOptions = { target: "ES2022", module: "ESNext", moduleResolution: "bundler", strict: true, noEmit: true, types: [] };
  writeFileSync(join(at, "tsconfig.json"), JSON.stringify({ compilerOptions, files: ["manifest.ts"] }));
  const said = spawnSync(process.execPath, [compiler, "-p", at, "--pretty", "false"], { encoding: "utf8" });
  if (said.status === 0) return [];
  const lines = `${said.stdout}${said.stderr}`.trim().split(/\r?\n/);
  return lines.filter((one) => one && !/^\s/.test(one)).map((one) => `manifest.json: ${one.replace(/^.*?error TS\d+: /, "")}`);
}

const UNREAD =
  "Tisty's own reading of the package, which is stricter: among others, how its files are named, how long each text is, addresses, versions, icons and colours, what each permission is narrowed to, locales, guides and document types";

const json = (path) => JSON.parse(readFileSync(path, "utf8"));

/** Runs every check on a plugin's folder. `judge` is Tisty's own reading; without it, what only it can tell is said as not checked. */
export async function checked(folder, judge = null) {
  const failed = [];
  const unchecked = [];
  const step = (name, wrong) => {
    console.log(`${wrong.length > 0 ? "x " : "ok"} ${name}`);
    for (const one of wrong) console.log(`     ${one}`);
    failed.push(...wrong);
    return wrong.length === 0;
  };

  if (!step("it has the structure of a plugin", misplaced(folder))) return { failed, unchecked };
  const [manifest, npm, lock] = ["manifest.json", "package.json", "package-lock.json"].map((name) => json(join(folder, name)));
  const id = String(manifest.id);
  step("manifest.json and package.json say the same", atOdds(manifest, npm));
  step("it takes only what package.json names, under licences that fit, and declares what it bundles", [
    ...unsaid(id, manifest, readdirSync(folder), lock),
    ...amissIn(id, npm, lock, sourcesOf(folder, id), manifest.uses),
  ]);

  const passes = (name, args) => step(name, run(folder, "npm", args) ? [] : [`npm ${args.join(" ")} failed`]);
  if (!passes("it installs, with no install script run", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"])) return { failed, unchecked };
  if (npm.scripts?.types && !passes("its types hold", ["run", "types"])) return { failed, unchecked };
  if (!step("manifest.json has every field it must, and none Tisty does not know", untyped(folder, manifest))) return { failed, unchecked };
  const { done, left } = rebuilt(folder, () => passes("it builds", ["run", "build"]));
  if (!done) return { failed, unchecked };
  if (!step("its build leaves package/", left ? [] : ["package/manifest.json is missing"])) return { failed, unchecked };
  if (!passes("its tests pass", ["test"])) return { failed, unchecked };

  const built = join(folder, "package");
  const stale = ["manifest.json", "LICENSE"].filter(
    (name) => !existsSync(join(built, name)) || !readFileSync(join(built, name)).equals(readFileSync(join(folder, name))),
  );
  step("package/ carries its manifest and its licence", stale.map((name) => `package/${name} is not the ${name} of the repository`));

  const { told, refused } = judge ? await judge(built) : read(built);
  const taken = judge ? "Tisty takes the package" : "it weighs what it may, and its permissions and pages are there";
  if (!step(taken, refused ?? [])) return { failed, unchecked };
  if (!judge) {
    unchecked.push(UNREAD);
    console.log(`-- not checked: ${UNREAD}`);
  }
  console.log(`     ${told.id} ${told.version}, ${told.license}, ${Math.ceil(told.weight / 1024)} KB of ${told.most / 1024} KB zipped`);
  const reviewed = told.permissions.filter((one) => ["risky", "critical"].includes(one.class));
  for (const one of reviewed) console.log(`     ${one.id} is ${one.class}: a person decides on it before the plugin is listed, and from a folder Tisty does not give it`);
  if (told.contributes.blocks.some((one) => one.language === "mermaid")) {
    console.log("     it draws the mermaid fence: a person decides on it before the plugin is listed, and from a folder Tisty refuses it");
  }

  const codes = Object.keys(told.headers)
    .filter((path) => /\.(?:m?js|html)$/.test(path))
    .map((path) => readFileSync(join(built, path), "utf8"));
  step("it asks for what it uses, and uses what it asks for", unmatched(told, named(codes, told.methods)));
  console.log("     A method whose name is put together while it runs is not seen here. This checks quality; what protects a person is Tisty, which refuses every call without its permission.");

  step("each of its pages opens in Tisty's isolation, with no error, and answers", await opened(built, told));
  return { failed, unchecked };
}

/** The last line, and the exit code: what was not checked is never told as passed. */
export function ended({ failed, unchecked }) {
  if (failed.length > 0) return { said: `x  ${failed.length} to fix`, code: 1 };
  if (unchecked.length === 0) return { said: "ok the plugin is ready", code: 0 };
  return {
    said: `ok all that was checked passes. Not checked, and Tisty may still refuse it when it is installed:\n   ${unchecked.join("\n   ")}`,
    code: 0,
  };
}

export async function told(folder, judge) {
  const { said, code } = ended(await checked(resolve(folder), judge));
  console.log(`\n${said}`);
  process.exitCode = code;
}

// Node resolves a linked folder in the address of this file and not in what it was asked to run. Only native knows a short name.
if (process.argv[1] && realpathSync.native(process.argv[1]) === realpathSync.native(fileURLToPath(import.meta.url))) {
  const args = process.argv.slice(2);
  const at = args.indexOf("--binary");
  const binary = at < 0 ? null : args.splice(at, 2)[1];
  const folder = args[0] ?? ".";
  if ((at >= 0 && !(binary && existsSync(binary))) || !existsSync(folder)) {
    console.error("node tisty/check.mjs [the plugin's folder] [--binary <a built tisty-check-plugin>]");
    process.exit(2);
  }
  await told(folder, binary ? judgedBy(resolve(binary)) : null);
}
