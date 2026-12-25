import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const CHANGES = "CHANGELOG.md";

const HEADING = /^##[ \t]+(\S+)(?:[ \t].*)?$/;
const LINE = /^[ \t]*[-*+][ \t]+(\S.*)$/;
const VERSION = /^\d+\.\d+\.\d+/;

/// What the changelog says of each version: the lines under `## 1.0.0`, which may have a date after it.
export function changesIn(text) {
  const said = new Map();
  let under = null;
  for (const line of text.replace(/<!--[\s\S]*?(?:-->|$)/g, "").split(/\r?\n/)) {
    const version = HEADING.exec(line)?.[1];
    if (version) {
      under = said.get(version) ?? [];
      said.set(version, under);
    } else if (/^#[ \t]/.test(line)) under = null;
    else if (under && LINE.test(line)) under.push(LINE.exec(line)[1].trim());
  }
  return said;
}

// Only in a repository of its own: the tags of one it is a folder of are not its versions.
function tagsOf(folder) {
  if (!existsSync(join(folder, ".git"))) return [];
  return (spawnSync("git", ["tag", "--list", "v*"], { cwd: folder, encoding: "utf8" }).stdout ?? "").split(/\r?\n/).map((tag) => tag.slice(1));
}

/// What is left to say of this version. The first one has nothing before it to tell apart, so nothing is asked of it.
export function untold(folder, version) {
  const at = join(folder, CHANGES);
  const said = changesIn(existsSync(at) ? readFileSync(at, "utf8") : "");
  if (said.get(version)?.length > 0) return [];
  const isUpdate = [...said.keys(), ...tagsOf(folder)].some((one) => VERSION.test(one) && one !== version);
  return isUpdate
    ? [`${CHANGES} does not say what changes in ${version}: add "## ${version}" with a line for each thing a person would notice, and for each permission or site that is new. Tisty asks for it from the second version on`]
    : [];
}
