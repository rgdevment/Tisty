import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// Each plugin with a build: its own folder, whose package/ must be what its code builds, byte for byte.
export function built(root) {
  if (!existsSync(root)) return [];
  return readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(root, entry.name, "package.json")))
    .filter((entry) => {
      const manifest = JSON.parse(readFileSync(join(root, entry.name, "package.json"), "utf8"));
      return typeof manifest.scripts?.build === "string";
    })
    .map((entry) => entry.name)
    .sort();
}

/// The check of the template, which every plugin of Tisty that carries its sdk/ has to pass.
export const CHECK = "node sdk/check.mjs --official";

const isOnTheBase = (at) => existsSync(join(at, "sdk"));
const scriptsOf = (at) => JSON.parse(readFileSync(join(at, "package.json"), "utf8")).scripts;

/// Which plugins are not on the base of the template yet, and which are and go round its check.
export function based(root) {
  const all = built(root).map((id) => ({ id, at: join(root, id) }));
  return {
    apart: all.filter(({ at }) => !isOnTheBase(at)).map(({ id }) => id),
    unchecked: all.filter(({ at }) => isOnTheBase(at) && scriptsOf(at).check !== CHECK).map(({ id }) => id),
  };
}

// The check of the template installs, builds and tests by itself, and leaves the package of its build.
export const stepsOf = ({ check, test }) =>
  check === CHECK
    ? [["run", "check"]]
    : [["ci", "--ignore-scripts", "--no-audit", "--no-fund"], ...(check ? [["run", "check"]] : []), ["run", "build"], ...(test ? [["test"]] : [])];

// Windows finds npm only through its shell; the arguments are this script's own, so one line is safe to hand it.
const run = (cwd, command, args) =>
  (process.platform === "win32"
    ? spawnSync([command, ...args].join(" "), { cwd, stdio: "inherit", shell: true })
    : spawnSync(command, args, { cwd, stdio: "inherit" })
  ).status === 0;

const changed = (cwd) => {
  const said = spawnSync("git", ["status", "--porcelain", "--", "package"], { cwd, encoding: "utf8" });
  return said.status !== 0 || said.stdout.trim() !== "";
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("../../core-plugins/", import.meta.url));
  const { apart, unchecked } = based(root);
  const wrong = unchecked.map((id) => `${id}: it carries sdk/, so the check in its package.json has to be "${CHECK}"`);
  for (const id of built(root)) {
    const at = join(root, id);
    if (!stepsOf(scriptsOf(at)).every((args) => run(at, "npm", args))) {
      wrong.push(`${id}: its code does not install, check, build or pass its tests`);
    } else if (changed(at)) {
      spawnSync("git", ["status", "--short", "--", "package"], { cwd: at, stdio: "inherit" });
      wrong.push(
        `core-plugins/${id}/package is not what its code builds: run npm run build in core-plugins/${id} and commit the package, then sign it again. If two builds of the same code differ, the build is not deterministic and its review cannot hold.`,
      );
    }
  }
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`::error::${one}`);
    process.exit(1);
  }
  if (apart.length > 0) console.log(`Not on the base of the template yet: ${apart.join(", ")}`);
  console.log(`ok ${built(root).join(", ") || "no plugin"} built to the bytes kept in the repository`);
}
