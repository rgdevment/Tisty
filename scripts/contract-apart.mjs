import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const SHIPPED = ["tisty-gui", "tisty-cli"];

export const carried = (tree) =>
  tree
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => /^schemars v1\./.test(line) || (/^tisty-plugin v/.test(line) && /\|(?:.*,)?(?:contract|officials)(?:,|$)/.test(line)));

function treeOf(name) {
  const ran = spawnSync("cargo", ["tree", "--locked", "--all-features", "-p", name, "-e", "normal", "--target", "all", "--prefix", "none", "-f", "{p}|{f}"], {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (ran.status !== 0) throw new Error(`cargo tree could not read ${name}: ${ran.stderr}`);
  if (!ran.stdout.includes("tisty-plugin v")) throw new Error(`${name} no longer takes tisty-plugin, so there is nothing to look at`);
  return ran.stdout;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const found = SHIPPED.flatMap((name) => [...new Set(carried(treeOf(name)))].map((line) => `${name} carries ${line}`));
  for (const line of found) console.error(`x  ${line}: only tisty-check-plugin writes the contract, and only tisty-officials brings the officials a build carries`);
  if (found.length > 0) process.exitCode = 1;
  else console.log(`ok nothing that writes the contract or brings the officials a build carries is in ${SHIPPED.join(" nor ")}`);
}
