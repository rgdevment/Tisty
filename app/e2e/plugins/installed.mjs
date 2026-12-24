// Lays a plugin of these cases down as Tisty keeps one the person installed by hand: its package, and its record apart.
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const config = (home) => join(home, "config", "sandboxes", "e2e");

export const installed = (home, name) => {
  const root = join(config(home), "private", "plugins");
  const { id, name: called, version, api, permissions } = JSON.parse(readFileSync(join(here, name, "manifest.json"), "utf8"));
  const at = join(root, "addons", id);
  cpSync(join(here, name), at, { recursive: true });
  cpSync(join(here, "probe", "bridge.js"), join(at, "bridge.js"));
  const files = Object.fromEntries(readdirSync(at).sort().map((file) => [file, sha256(readFileSync(join(at, file)))]));
  const grants = permissions.map(({ id: asked, required, kind }) => ({ id: asked, required, reach: kind ? { type: kind } : "everything" }));
  mkdirSync(join(root, "addon-records"), { recursive: true });
  writeFileSync(
    join(root, "addon-records", `${id}.json`),
    JSON.stringify({ id, name: called, version, api, print: sha256(JSON.stringify(files)), provenance: "loose", declared: grants, granted: grants }),
  );
  const toml = join(config(home), "config.toml");
  writeFileSync(toml, `plugins_community = true\n${readFileSync(toml, "utf8").replace(/^plugins_community.*\n/m, "")}`);
  return id;
};

// What the plugin wrote in its own store, as the disk holds it now.
export const storeOf = (home, id) => {
  try {
    return JSON.parse(readFileSync(join(config(home), "private", "addon-store", `${id}.json`), "utf8"));
  } catch {
    return {};
  }
};
