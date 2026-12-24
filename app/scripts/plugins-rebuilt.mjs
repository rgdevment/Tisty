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

/// The check of the template, which installs, builds and tests by itself, and leaves the package of its build.
export const CHECK = "node sdk/check.mjs --official";

/// Which plugins are not on the base of the template, or go round its check.
export const offTheBase = (root) =>
  built(root).filter((id) => {
    const { scripts } = JSON.parse(readFileSync(join(root, id, "package.json"), "utf8"));
    return !existsSync(join(root, id, "sdk")) || scripts.check !== CHECK;
  });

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
  const off = offTheBase(root);
  const wrong = off.map((id) => `${id}: it has to carry the sdk/ of the template, and the check in its package.json has to be "${CHECK}"`);
  for (const id of built(root).filter((one) => !off.includes(one))) {
    const at = join(root, id);
    if (!run(at, "npm", ["run", "check"])) {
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
  console.log(`ok ${built(root).join(", ") || "no plugin"} built to the bytes kept in the repository`);
}
