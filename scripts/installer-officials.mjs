// An installer carries the official plugins only when it is built with the `plugins` flag of features.toml on.
// Usage: node scripts/installer-officials.mjs <path to *-setup.exe>, with the TISTY_FLAGS it was built with.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

// Tisty keeps an id for each official it carries, and one for itself.
const RULES = JSON.parse(readFileSync(new URL("../templates/plugin/sdk/rules.json", import.meta.url), "utf8"));
export const OFFICIALS = RULES.reserved.filter((id) => id !== "tisty").sort();

export const flagOn = (features, wanted = "", name = "plugins") => {
  const kept = features.match(new RegExp(`^\\s*${name}\\s*=\\s*(true|false)\\s*$`, "m"));
  if (!kept) throw new Error(`features.toml holds no ${name}`);
  let on = kept[1] === "true";
  for (const one of wanted.split(",").map((said) => said.trim())) {
    if (one === name) on = true;
    if (one.startsWith("-") && one.slice(1).trim() === name) on = false;
  }
  return on;
};

// NSIS keeps folders of its own, as $PLUGINSDIR, so only a folder named exactly `plugins` counts.
export const officialsIn = (paths) => {
  const found = new Map();
  for (const path of paths) {
    const inside = path.replaceAll("\\", "/").match(/(?:^|\/)plugins\/([^/]+)\/(.+)$/);
    if (inside) found.set(inside[1], [...(found.get(inside[1]) ?? []), inside[2]]);
  }
  return found;
};

export const judged = (paths, on) => {
  if (paths.length === 0) return { ok: false, said: "the installer lists no file, so nothing can be said of it" };
  const found = officialsIn(paths);
  const ids = [...found.keys()].sort();
  if (!on)
    return ids.length === 0
      ? { ok: true, said: "the plugins flag is off and the installer carries no official plugin" }
      : { ok: false, said: `the plugins flag is off and the installer still carries ${ids.join(", ")}` };
  const strange = ids.filter((id) => !OFFICIALS.includes(id));
  if (strange.length > 0) return { ok: false, said: `the installer carries ${strange.join(", ")} among the officials, and Tisty has none called so` };
  const lacking = OFFICIALS.filter((id) => !found.get(id)?.includes("manifest.json"));
  return lacking.length === 0
    ? { ok: true, said: `the plugins flag is on and the installer carries ${ids.join(", ")}` }
    : { ok: false, said: `the plugins flag is on and the installer has no manifest.json of ${lacking.join(", ")}` };
};

const listed = (setup) => {
  const seven = ["7z", "C:/Program Files/7-Zip/7z.exe"].find(
    (one) => (one === "7z" ? spawnSync(one, ["i"]).status === 0 : existsSync(one)),
  );
  if (!seven) throw new Error("7-Zip is needed to look inside the installer");
  const told = spawnSync(seven, ["l", "-slt", setup], { encoding: "utf8", maxBuffer: 64 << 20 });
  if (told.status !== 0) throw new Error(`7-Zip could not open ${setup}: ${told.stderr || told.stdout}`);
  // The first path is the installer's own.
  return [...told.stdout.matchAll(/^Path = (.+?)\r?$/gm)].map((one) => one[1]).slice(1);
};

if (process.argv[1]?.endsWith("installer-officials.mjs")) {
  const setup = process.argv[2];
  if (setup === undefined) {
    console.error("usage: node scripts/installer-officials.mjs <path to the *-setup.exe>");
    process.exitCode = 2;
  } else {
    const features = readFileSync(new URL("../features.toml", import.meta.url), "utf8");
    const { ok, said } = judged(listed(setup), flagOn(features, process.env.TISTY_FLAGS));
    console.log(`${ok ? "ok" : "x "} ${said}`);
    if (!ok) process.exitCode = 1;
  }
}
