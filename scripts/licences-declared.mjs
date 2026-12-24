import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const LICENCE = "AGPL-3.0-only";
// What someone starts their own project from is theirs to license, so it does not carry the project's.
const STARTED_FROM = "templates/";
// What a plugin is made with or started from is free to take into any other.
const FOR_PLUGINS = { licence: "MIT", at: /^(?:packages\/tisty-api|core-plugins\/(?:agents|diary|ideas))\/package\.json$/ };

const cargoSaysIt = (text) => /^license(\.workspace\s*=\s*true|\s*=\s*"AGPL-3\.0-only")\s*$/m.test(text);

export const saysItsLicence = (path, text) =>
  path.endsWith("Cargo.toml") ? cargoSaysIt(text) : JSON.parse(text).license === (FOR_PLUGINS.at.test(path) ? FOR_PLUGINS.licence : LICENCE);

export const undeclared = (manifests, readOne) => manifests.filter((path) => !path.startsWith(STARTED_FROM) && !saysItsLicence(path, readOne(path)));

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const tracked = execFileSync("git", ["ls-files", "package.json", "Cargo.toml", "*/package.json", "*/Cargo.toml"], {
    encoding: "utf8",
  });
  const manifests = tracked.split(/\r?\n/).filter(Boolean);
  if (manifests.length === 0) throw new Error("git named no manifests");
  const missing = undeclared(manifests, (path) => readFileSync(path, "utf8"));
  console.log(missing.join(", "));
  process.exitCode = missing.length ? 1 : 0;
}
