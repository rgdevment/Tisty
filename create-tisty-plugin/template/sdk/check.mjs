import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { disordered } from "./base.mjs";
import { untold } from "./changes.mjs";
import { mapsOf } from "./coverage.mjs";
import { amissIn, sourcesOf, unsaid } from "./deps.mjs";
import { dead, formsIn } from "./forms.mjs";
import { touched } from "./kit.mjs";
import { opened } from "./pages.mjs";
import { ADDS, added, misnamed, read, real, tooEarly, unfiled } from "./reading.mjs";
import { RULES } from "./rules.mjs";
import { besideKinds, idle, KINDS, leftOut, oneWay, tested, testsIn, thin } from "./testing.mjs";

/// Tisty checks its own plugins by this word, and refuses any other said to be one.
export const OFFICIAL = "--official";
const HERE = fileURLToPath(new URL(".", import.meta.url));

const FILES = ["manifest.json", "package.json", "package-lock.json", "LICENSE", "README.md"];
const FOLDERS = ["src", "locales", "tests"];

// An annex the licence names goes wherever the licence does.
const annexesOf = ({ license }) => (String(license).includes("LicenseRef-ART-") ? ["ART.md"] : []);

export function misplaced(folder) {
  const is = (name, kind) => existsSync(join(folder, name)) && statSync(join(folder, name))[kind]();
  const holds = (name, ending) =>
    is(name, "isDirectory") && readdirSync(join(folder, name), { recursive: true }).some((one) => ending.test(one));
  return [
    ...FILES.filter((name) => !is(name, "isFile")).map((name) => `${name} is missing`),
    ...FOLDERS.filter((name) => !is(name, "isDirectory")).map((name) => `${name}/ is missing`),
    ...(is("tests", "isDirectory") ? KINDS.filter((kind) => testsIn(folder, kind).length === 0).map((kind) => `tests/${kind}/ has no *.test.ts`) : []),
    ...leftOut(folder).map((name) => `${name} would never run: Node takes *.test.ts, so test what it draws in the page your build left`),
    ...(is("locales", "isDirectory") && !holds("locales", /^en\.json$/)
      ? ["locales/ has no en.json, the language Tisty falls back to"]
      : []),
  ];
}

export const lacking = (folder, manifest) =>
  annexesOf(manifest).filter((name) => !existsSync(join(folder, name))).map((name) => `manifest.json says its license is ${manifest.license}, and ${name} is missing`);

export function atOdds(manifest, npm) {
  const wrong = ["version", "license"]
    .filter((field) => manifest[field] !== npm[field])
    .map((field) => `manifest.json says the ${field} is ${manifest[field]}, and package.json ${npm[field]}`);
  for (const script of ["types", "build", "test"]) {
    if (!npm.scripts?.[script]) wrong.push(`package.json has no ${script} script`);
  }
  return wrong;
}

const QUOTED = /(["'`])([a-z]+(?:\.[a-z][A-Za-z]*)+)\1/g;

export const named = (codes, methods) =>
  new Set(codes.flatMap((code) => [...code.matchAll(QUOTED)].map(([, , name]) => name)).filter((name) => Object.hasOwn(methods, name)));

// What Tisty holds to a permission with no call that is opened by it.
const HELD = {
  "docs.read": { beside: ["links.read", "events.hear"], menus: ["doc", "folder"], kinds: ["cards", "sheets"], calls: ["ui.copy", "ui.open"] },
  "docs.write": { beside: [], menus: [], kinds: ["sheets"], calls: [] },
  "tasks.read": { beside: ["links.read", "events.hear"], menus: ["task", "list"], kinds: [], calls: ["ui.copy", "ui.open"] },
};

const heldTo = (id, contributes, calls, asked) =>
  Object.hasOwn(HELD, id) &&
  (HELD[id].beside.some((one) => asked.has(one)) ||
    HELD[id].calls.some((one) => calls.has(one)) ||
    HELD[id].kinds.some((kind) => added(contributes, kind).length > 0) ||
    added(contributes, "bars").some((one) => HELD[id].menus.includes(one.where)));

const SHEETS = { "ui.sheets": true, "ui.sheets-others": false };
const isOwn = (id, { kind }) => kind.startsWith(`${id}/`);

export function unmatched(told, calls) {
  const asked = new Set(told.permissions.map((one) => one.id));
  const wrong = [];
  for (const name of calls) {
    const opens = told.methods[name];
    if (opens.length > 0 && !opens.some((one) => asked.has(one))) {
      wrong.push(`the package calls ${name} and manifest.json does not ask for ${opens.join(" or ")}: ask for it, with its why, or take the call out`);
    }
    for (const one of told.also?.[name] ?? []) {
      if (!asked.has(one)) wrong.push(`the package calls ${name} and manifest.json does not ask for ${one}, which it needs as well: ask for it, with its why, or take the call out`);
    }
  }
  for (const { id } of told.permissions) {
    if (heldTo(id, told.contributes, calls, asked)) continue;
    const spare = (why) => wrong.push(`manifest.json asks for ${id} and ${why}`);
    const kind = ADDS[id];
    const own = Object.keys(told.methods).filter((name) => told.methods[name][0] === id);
    const needed = [...calls].some((name) => [told.also, told.may].some((all) => all?.[name]?.includes(id)));
    if (Object.hasOwn(SHEETS, id)) {
      const shown = added(told.contributes, "sheets").some((one) => isOwn(told.id, one) === SHEETS[id]);
      if (!shown) spare(`contributes no sheet for a type of ${SHEETS[id] ? "its own" : "another"}: add one to contributes, or take the permission out`);
    } else if (kind && added(told.contributes, kind).length === 0) spare(`contributes no ${kind}: add one to contributes, or take the permission out`);
    else if (id === "docs.locked" && !["docs.read", "docs.private"].some((one) => asked.has(one))) spare("not for docs.read or docs.private, which it widens: ask for one of them too, or take it out");
    else if (!needed && own.length > 0 && (!kind || id === "settings.own") && !own.some((name) => calls.has(name))) {
      spare(`the package calls none of ${own.join(", ")}: call one, or take the permission out`);
    }
  }
  return wrong;
}

/// What the plugin uses that the next major version of Tisty lets go of. It works until then, so it fails nothing.
export function leaving(told, calls, { calls: gone = {}, permissions = {} } = RULES.deprecated ?? {}) {
  const said = (name, { since, instead }, how) => `${how} ${name}, which goes away in the next major version of Tisty, said since ${since}: use ${instead}`;
  return [
    ...[...calls].filter((one) => Object.hasOwn(gone, one)).map((one) => said(one, gone[one], "the package calls")),
    ...told.permissions.filter(({ id }) => Object.hasOwn(permissions, id)).map(({ id }) => said(id, permissions[id], "manifest.json asks for")),
  ];
}

const run = (cwd, command, args, more = {}) => {
  const env = { ...process.env, ...more };
  console.log(`   ${[command, ...args].join(" ")}`);
  const said =
    process.platform === "win32"
      ? spawnSync([command, ...args].join(" "), { cwd, env, stdio: "inherit", shell: true })
      : spawnSync(command, args, { cwd, env, stdio: "inherit" });
  return said.status === 0;
};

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

export const untyped = (folder, manifest) =>
  mistyped(folder, "manifest", (types) => `import type { PluginManifest } from ${types};\nexport const manifest: PluginManifest = ${JSON.stringify(manifest, null, 2)};\n`).map((one) => `manifest.json: ${one}`);

export function mistyped(folder, name, code) {
  let compiler;
  try {
    compiler = join(dirname(createRequire(join(resolve(folder), "package.json")).resolve("typescript/package.json")), "bin", "tsc");
  } catch {
    return ["typescript is not among its devDependencies, and this is read with it"];
  }
  const at = join(folder, "node_modules", ".tisty");
  mkdirSync(at, { recursive: true });
  const types = relative(at, join(HERE, "api")).replaceAll("\\", "/");
  writeFileSync(join(at, `${name}.ts`), code(JSON.stringify(types)));
  const compilerOptions = { target: "ES2022", module: "ESNext", moduleResolution: "bundler", strict: true, noEmit: true, types: [] };
  writeFileSync(join(at, "tsconfig.json"), JSON.stringify({ compilerOptions, files: [`${name}.ts`] }));
  const said = spawnSync(process.execPath, [compiler, "-p", at, "--pretty", "false"], { encoding: "utf8" });
  if (said.status === 0) return [];
  const lines = `${said.stdout}${said.stderr}`.trim().split(/\r?\n/);
  return lines.filter((one) => one && !/^\s/.test(one)).map((one) => one.replace(/^.*?error TS\d+: /, ""));
}

const UNREAD =
  "Tisty's own reading of the package, which is stricter: among others, how its files are named, how long its hints, options, folders and starters are, addresses, versions, the colours of a theme, what each permission is narrowed to, locales, guides and document types";

const json = (path) => JSON.parse(readFileSync(path, "utf8"));

/// What an author wrote in sdk/, which Tisty takes only as it left it, and the way back.
export const rewritten = (folder) =>
  existsSync(join(folder, "sdk"))
    ? touched(join(folder, "sdk")).map((one) => `${one}. What is yours goes in src/: take it there, and npm run update -- --anyway brings back the files of Tisty`)
    : [];

/// Tisty asks for a copy of the manifest with the same bytes, and there every line ends with LF.
export function endedApart(folder) {
  const { stdout } = spawnSync("git", ["ls-files", "--eol", "--", "manifest.json"], { cwd: folder, encoding: "utf8" });
  return /^i\/(?:crlf|mixed)\s/.test(stdout ?? "")
    ? ['git keeps manifest.json with the line endings of Windows, and Tisty would refuse its copy, which ends each line with LF: put "* text=auto eol=lf" in .gitattributes, run git add --renormalize . and commit it before you tag the version']
    : [];
}

export async function checked(folder, { judge = null, official = false } = {}) {
  const failed = [];
  const unchecked = [];
  const warned = [];
  const step = (name, wrong) => {
    console.log(`${wrong.length > 0 ? "x " : "ok"} ${name}`);
    for (const one of wrong) console.log(`     ${one}`);
    failed.push(...wrong);
    return wrong.length === 0;
  };

  if (!step("it has the structure of a plugin", misplaced(folder))) return { failed, unchecked, warned };
  const [manifest, npm, lock] = ["manifest.json", "package.json", "package-lock.json"].map((name) => json(join(folder, name)));
  const id = String(manifest.id);
  step("manifest.json and package.json say the same", atOdds(manifest, npm));
  step("its licence is whole", lacking(folder, manifest));
  warned.push(...untold(folder, String(manifest.version)), ...endedApart(folder));
  step("each part is in its place, and takes only from where it may", disordered(folder, manifest));
  step("sdk/ is as Tisty left it", rewritten(folder));
  step("it takes only what package.json names, under licences that fit, and declares what it bundles", [
    ...unsaid(id, manifest, readdirSync(folder), lock),
    ...amissIn(id, npm, lock, sourcesOf(folder, id), manifest.uses),
  ]);

  const passes = (name, args, env) => step(name, run(folder, "npm", args, env) ? [] : [`npm ${args.join(" ")} failed`]);
  if (!passes("it installs, with no install script run", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"])) return { failed, unchecked, warned };
  if (!passes("its types hold", ["run", "types"])) return { failed, unchecked, warned };
  if (!step("manifest.json has every field it must, and none Tisty does not know", untyped(folder, manifest))) return { failed, unchecked, warned };
  step("the first Tisty it runs on has the API it is written for", tooEarly(manifest));
  step("it says what it is filed under", unfiled(manifest));
  const { done, left } = rebuilt(folder, () => passes("it builds", ["run", "build"], { TISTY_MAPS: "1" }));
  if (!done) return { failed, unchecked, warned };
  if (!step("its build leaves package/", left ? [] : ["package/manifest.json is missing"])) return { failed, unchecked, warned };

  const built = join(folder, "package");
  const maps = mapsOf(built);
  const stale = ["manifest.json", "LICENSE", ...annexesOf(manifest)].filter(
    (name) => !existsSync(join(built, name)) || !readFileSync(join(built, name)).equals(readFileSync(join(folder, name))),
  );
  step("package/ carries its manifest and its licence", stale.map((name) => `package/${name} is not the ${name} of the repository`));

  const { told, refused } = judge ? await judge(built) : read(built);
  const taken = judge ? "Tisty takes the package" : "it weighs what it may, and its permissions and pages are there";
  if (!step(taken, [...(judge ? [] : misnamed(id, official)), ...(refused ?? [])])) return { failed, unchecked, warned };
  if (!judge) {
    unchecked.push(UNREAD);
    console.log(`-- not checked: ${UNREAD}`);
  }
  console.log(`     ${told.id} ${told.version}, ${told.license}, ${Math.ceil(told.weight / 1024)} KB of ${told.most / 1024} KB zipped`);
  const reviewed = official ? [] : told.permissions.filter((one) => ["risky", "critical"].includes(one.class));
  for (const one of reviewed) console.log(`     ${one.id} is ${one.class}: a person decides on it before the plugin is listed, and from a folder whoever installs it accepts it on its own`);
  for (const [tongue, ids] of Object.entries(told.unsaid)) {
    console.log(`!    a person who uses Tisty in "${tongue}" reads in the manifest's words why it asks for ${ids.join(", ")}: say it under "permissions" in locales/${tongue}.json`);
  }
  if (!official && told.contributes.blocks.some((one) => one.language === "mermaid")) {
    console.log("     it draws the mermaid fence: a person decides on it before the plugin is listed, and from a folder Tisty refuses it");
  }

  const pages = Object.keys(told.headers).filter((path) => path.endsWith(".html"));
  warned.push(...dead(formsIn(folder, built, pages, maps)));

  const codes = Object.keys(told.headers)
    .filter((path) => /\.(?:m?js|html)$/.test(path))
    .map((path) => readFileSync(join(built, path), "utf8"));
  const calls = named(codes, told.methods);
  step("it asks for what it uses, and uses what it asks for", unmatched(told, calls));
  warned.push(...leaving(told, calls));
  console.log("     A method whose name is put together while it runs is not seen here. This checks quality; what protects a person is Tisty, which refuses every call without its permission.");

  warned.push(...besideKinds(folder));
  const tests = tested(folder);
  if (step("its unit, integration and e2e tests pass", tests.failed)) {
    step("each kind of test runs the plugin", idle(tests));
    step("its integration tests see each call answered, and denied", oneWay(calls, told, tests.seen));
    const { wrong, told: ran = [] } = thin(folder, built, maps, tests, official ? npm.tistyCopies : []);
    step("its tests run enough of its code", wrong);
    for (const one of ran) console.log(`     ${one}`);
  }

  step("each of its pages opens in Tisty's isolation, with no error, and answers", await opened(built, told));
  return { failed, unchecked, warned };
}

export function ended({ failed, unchecked, warned = [] }) {
  const beside = warned.map((one) => `!  ${one}\n`).join("");
  if (failed.length > 0) return { said: `${beside}x  ${failed.length} to fix`, code: 1 };
  if (unchecked.length === 0) return { said: `${beside}ok the plugin is ready`, code: 0 };
  return {
    said: `${beside}ok all that was checked passes. Not checked, and Tisty may still refuse it when it is installed:\n   ${unchecked.join("\n   ")}`,
    code: 0,
  };
}

export async function told(folder, how) {
  const { said, code } = ended(await checked(resolve(folder), how));
  console.log(`\n${said}`);
  process.exitCode = code;
}

if (process.argv[1] && real(process.argv[1]) === real(fileURLToPath(import.meta.url))) {
  const args = process.argv.slice(2);
  const at = args.indexOf("--binary");
  const binary = at < 0 ? null : args.splice(at, 2)[1];
  const official = args.includes(OFFICIAL);
  const [folder = "."] = args.filter((one) => one !== OFFICIAL);
  if ((at >= 0 && !(binary && existsSync(binary))) || !existsSync(folder)) {
    console.error("node sdk/check.mjs [the plugin's folder] [--binary <a built tisty-check-plugin>]");
    process.exit(2);
  }
  await told(folder, { official, judge: binary ? judgedBy(resolve(binary), official ? [OFFICIAL] : []) : null });
}
