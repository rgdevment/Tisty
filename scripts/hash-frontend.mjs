import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const files = [];
const walk = (entry) => {
  const info = statSync(entry);
  if (info.isDirectory()) {
    for (const child of readdirSync(entry).sort()) {
      walk(join(entry, child));
    }
  } else {
    files.push(entry.replaceAll("\\", "/"));
  }
};

for (const root of ["app/dist", "THIRD-PARTY-BUNDLED.md", "THIRD-PARTY-LICENSES.md"]) {
  walk(root);
}
files.sort();

const hash = createHash("sha256");
for (const file of files) {
  hash.update(file);
  hash.update("\0");
  hash.update(readFileSync(file));
  hash.update("\0");
}
process.stdout.write(`${hash.digest("hex")}\n`);
