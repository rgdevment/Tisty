import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, posix, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

// Tisty's own list, in Rust: the licences a plugin and what it bundles may be under. Build tools stay out of the bundle and install with --ignore-scripts.
const RULED = readFileSync(new URL("../../crates/tisty-plugin/src/license.rs", import.meta.url), "utf8");
const listed = (name) =>
  [...(RULED.match(new RegExp(`const ${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`))?.[1] ?? "").matchAll(/"([^"]+)"/g)].map(
    ([, one]) => one,
  );
export const LICENCES = new Set([
  ...listed("LICENSES"),
  ...listed("GNU").flatMap((one) => [`${one}-only`, `${one}-or-later`]),
]);

const INSTALL_SCRIPTS = ["preinstall", "install", "postinstall", "prepare"];
const EXACT = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
const FROM = /(?:import|export)\s[^"']*?from\s*["']([^"']+)["']|import\s*\(\s*["']([^"']+)["']\s*\)|import\s+["']([^"']+)["']/g;
const OWN_API = "tisty-api";

const filesOf = (folder) =>
  existsSync(folder)
    ? readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
        const at = join(folder, entry.name);
        return entry.isDirectory() ? filesOf(at) : /\.(?:m?[jt]sx?)$/.test(entry.name) ? [at] : [];
      })
    : [];

export const importsIn = (code) =>
  [...code.matchAll(FROM)].map((found) => found[1] ?? found[2] ?? found[3]);

const bare = (from) => {
  const parts = from.split("/");
  return from.startsWith("@") ? parts.slice(0, 2).join("/") : parts[0];
};

const inBundle = (lock) =>
  Object.entries(lock?.packages ?? {}).filter(([at, one]) => at && !one.dev && !one.link);

// An alias keeps the real package in the entry's own name, and that one is what the plugin bundles.
const packageAt = (at, one) => one.name ?? at.replace(/^.*node_modules\//, "");

// What the plugin's manifest.json says of its package against what is there: Tisty reads only the first.
export function unsaid(name, plugin, files, lock) {
  const wrong = [];
  const said = (why) => wrong.push(`${name}: ${why}`);
  const guided = (plugin.permissions ?? []).some((one) => one.id === "mcp.guide");
  if (guided && !files.includes("guide.md")) said("asks for mcp.guide and has no guide.md");
  if (!guided && files.some((one) => /^guide(\.[a-z]+)?\.md$/.test(one))) {
    said("has a guide and does not ask for mcp.guide");
  }
  const written = (one) => `${one.name} ${one.version} (${one.license ?? "no licence"})`;
  const carried = new Set(inBundle(lock).map(([at, one]) => written({ ...one, name: packageAt(at, one) })));
  const declared = new Set((plugin.bundles ?? []).map(written));
  for (const one of carried) if (!declared.has(one)) said(`bundles ${one}, which manifest.json does not declare`);
  for (const one of declared) if (!carried.has(one)) said(`declares ${one}, which it does not bundle`);
  return wrong;
}

export function amissIn(name, manifest, lock, sources, uses = []) {
  const wrong = [];
  const said = (why) => wrong.push(`${name}: ${why}`);
  const scripts = manifest.scripts ?? {};
  for (const step of INSTALL_SCRIPTS) {
    if (scripts[step]) said(`package.json runs a \`${step}\` script`);
  }
  const deps = manifest.dependencies ?? {};
  for (const [one, version] of Object.entries({ ...deps, ...(manifest.devDependencies ?? {}) })) {
    if (!EXACT.test(version) && !version.startsWith("file:")) {
      said(`${one} is asked for as \`${version}\`, not one exact version`);
    }
  }
  if (!lock) said("has no package-lock.json");
  for (const [at, one] of inBundle(lock)) {
    if (one.hasInstallScript) said(`${at} runs an install script`);
    if (!LICENCES.has(one.license)) {
      said(`${at} is under ${one.license ?? "no licence"}, which a plugin cannot bundle`);
    }
  }
  const shared = uses.map((one) => one.slice(0, one.lastIndexOf("@")));
  for (const [file, code] of sources) {
    for (const from of importsIn(code)) {
      if (from === OWN_API) continue;
      if (from.startsWith(".")) {
        // Relative stays inside the plugin's own folder: climbing out would bundle code its list never named.
        const landed = posix.normalize(posix.join(posix.dirname(file), from));
        if (!landed.startsWith(`${name}/`)) said(`${file} imports ${from}, outside its own folder`);
        continue;
      }
      if (!Object.hasOwn(deps, bare(from)) && !shared.includes(bare(from))) said(`${file} imports ${from}, which package.json does not name`);
    }
  }
  return wrong;
}

/** Each code file of a plugin's src/, by its path under the plugin's own name. */
export const sourcesOf = (folder, name) =>
  filesOf(join(folder, "src")).map((at) => [`${name}/${relative(folder, at).split(sep).join("/")}`, readFileSync(at, "utf8")]);

const jsonAt = (path) => (existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : null);

export function amiss(root) {
  if (!existsSync(root)) return [];
  return readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap(({ name }) => {
      const own = join(root, name);
      const plugin = jsonAt(join(own, "manifest.json"));
      const manifest = jsonAt(join(own, "package.json"));
      const lock = jsonAt(join(own, "package-lock.json"));
      return [
        ...(plugin ? unsaid(name, plugin, readdirSync(own), lock) : []),
        ...(manifest ? amissIn(name, manifest, lock, sourcesOf(own, name), plugin?.uses) : []),
      ];
    });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("../../core-plugins/", import.meta.url));
  const wrong = amiss(root);
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  console.log("ok each plugin takes only what its package.json names, under licences that fit the AGPL, and declares them and its guide");
}
