import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { filesIn } from "./reading.mjs";

export const KIT = "kit.json";

// What a Mac leaves in each folder it opens. Any other hidden file is told as one more.
const OF_FINDER = /(?:^|\/)\.DS_Store$/;
// Git may write the ends of the lines in another way on Windows.
export const printOf = (text) => createHash("sha256").update(text.replaceAll("\r\n", "\n")).digest("hex");

/// The print of each file of the kit but this list. What is about to be written stands in for what is there.
export const printsOf = (kit, written = {}) =>
  Object.fromEntries(
    [...new Set([...filesIn(kit), ...Object.keys(written)])]
      .filter((name) => name !== KIT && !OF_FINDER.test(name))
      .sort()
      .map((name) => [name, printOf(written[name] ?? readFileSync(join(kit, name), "utf8"))]),
  );

/// The print each file had when Tisty wrote it, or none where the list is not there to say.
export function leftIn(kit) {
  try {
    return JSON.parse(readFileSync(join(kit, KIT), "utf8")).files ?? {};
  } catch {
    return {};
  }
}

/// Which files of sdk/ are not as Tisty left them.
export function touched(kit) {
  const files = leftIn(kit);
  if (Object.keys(files).length === 0) return [`sdk/${KIT} is not there, or cannot be read`];
  const now = printsOf(kit);
  const names = [...new Set([...Object.keys(files), ...Object.keys(now)])].sort();
  return names
    .filter((name) => files[name] !== now[name])
    .map((name) => `sdk/${name} ${now[name] === undefined ? "is missing" : files[name] === undefined ? "is not Tisty's" : "was changed"}`);
}
