import { spawn, spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, renameSync, rmSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { amissIn, sourcesOf, unsaid } from "../app/scripts/plugin-deps.mjs";
import { opened } from "./check-plugin-frames.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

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

// Each is only for what it adds to the window: Tisty already refuses one added without it.
const ADDS = { "ui.commands": "commands", "ui.views": "views", "ui.bars": "bars", "ui.blocks": "blocks", "settings.own": "settings" };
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
    else if (kind && told.contributes[kind].length === 0) spare(`contributes no ${kind}: add one to contributes, or take the permission out`);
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

// Tisty's own rules, from the crate the app installs a plugin with: none of them is written again here.
const judged = (built) =>
  new Promise((done, failed) => {
    const asked = spawn("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--", built], { cwd: ROOT });
    const [out, err] = [[], []];
    asked.stdout.on("data", (one) => out.push(one));
    asked.stderr.on("data", (one) => err.push(one));
    asked.on("error", failed);
    asked.on("close", (code) => {
      const text = (all) => Buffer.concat(all).toString("utf8").trim();
      done(code === 0 ? { told: JSON.parse(text(out)) } : { refused: text(err) });
    });
  });

const json = (path) => JSON.parse(readFileSync(path, "utf8"));

async function checked(folder) {
  const failed = [];
  const step = (name, wrong) => {
    console.log(`${wrong.length > 0 ? "x " : "ok"} ${name}`);
    for (const one of wrong) console.log(`     ${one}`);
    failed.push(...wrong);
    return wrong.length === 0;
  };

  if (!step("it has the structure of a plugin", misplaced(folder))) return failed;
  const [manifest, npm, lock] = ["manifest.json", "package.json", "package-lock.json"].map((name) => json(join(folder, name)));
  const id = String(manifest.id);
  step("manifest.json and package.json say the same", atOdds(manifest, npm));
  step("it takes only what package.json names, under licences that fit, and declares what it bundles", [
    ...unsaid(id, manifest, readdirSync(folder), lock),
    ...amissIn(id, npm, lock, sourcesOf(folder, id), manifest.uses),
  ]);

  const passes = (name, args) => step(name, run(folder, "npm", args) ? [] : [`npm ${args.join(" ")} failed`]);
  if (!passes("it installs, with no install script run", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"])) return failed;
  if (npm.scripts?.check && !passes("its own check passes", ["run", "check"])) return failed;
  const { done, left } = rebuilt(folder, () => passes("it builds", ["run", "build"]));
  if (!done) return failed;
  if (!step("its build leaves package/", left ? [] : ["package/manifest.json is missing"])) return failed;
  if (!passes("its tests pass", ["test"])) return failed;

  const built = join(folder, "package");
  const stale = ["manifest.json", "LICENSE"].filter(
    (name) => !existsSync(join(built, name)) || !readFileSync(join(built, name)).equals(readFileSync(join(folder, name))),
  );
  step("package/ carries its manifest and its licence", stale.map((name) => `package/${name} is not the ${name} of the repository`));

  const { told, refused } = await judged(built);
  if (!step("Tisty takes the package", refused ? [refused] : [])) return failed;
  console.log(`     ${told.id} ${told.version}, ${told.license}, ${Math.ceil(told.weight / 1024)} KB of ${told.most / 1024} KB zipped`);
  const reviewed = told.permissions.filter((one) => ["risky", "critical"].includes(one.class));
  for (const one of reviewed) console.log(`     ${one.id} is ${one.class}: a person decides on it before the plugin is listed`);

  const codes = Object.keys(told.headers)
    .filter((path) => /\.(?:m?js|html)$/.test(path))
    .map((path) => readFileSync(join(built, path), "utf8"));
  step("it asks for what it uses, and uses what it asks for", unmatched(told, named(codes, told.methods)));
  console.log("     A method whose name is put together while it runs is not seen here. This checks quality; what protects a person is Tisty, which refuses every call without its permission.");

  step("each of its pages opens in Tisty's isolation, with no error, and answers", await opened(built, told));
  return failed;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [folder] = process.argv.slice(2);
  if (!folder || !existsSync(folder)) {
    console.error("name the plugin's folder: node scripts/check-plugin.mjs <folder>");
    process.exit(2);
  }
  const failed = await checked(resolve(folder));
  console.log(failed.length > 0 ? `\nx  ${failed.length} to fix` : "\nok the plugin is ready");
  process.exitCode = failed.length > 0 ? 1 : 0;
}
