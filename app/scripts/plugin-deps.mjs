import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { amissIn, sourcesOf, unsaid } from "../../templates/plugin/tisty/deps.mjs";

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
