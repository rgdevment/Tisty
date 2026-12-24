import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const plain = (at) => readFileSync(at, "utf8").replaceAll("\r\n", "\n").trim();

/// The licences of what the package carries: of each library, and of what was copied into the code, from each `*-notice.txt`.
export function noticesOf(folder) {
  const byHand = readdirSync(folder).filter((name) => name.endsWith("-notice.txt")).sort();
  const lock = JSON.parse(readFileSync(join(folder, "package-lock.json"), "utf8"));
  const libraries = Object.entries(lock.packages)
    .filter(([path, one]) => path && !one.dev && !one.link)
    .map(([path, { version }]) => ({ path, version, name: path.replace(/^.*node_modules\//, "") }))
    .sort((one, other) => (one.name < other.name ? -1 : 1))
    .flatMap(({ path, version, name }) => {
      const licence = readdirSync(join(folder, path)).find((one) => /^(licen[cs]e|copying)/i.test(one));
      if (licence) return [`${name} ${version}\n\n${plain(join(folder, path, licence))}`];
      const mine = `${name.replace("/", "-")}-notice.txt`;
      if (byHand.includes(mine)) return [];
      throw new Error(`${name} ships no licence file to carry: write its licence in ${mine}`);
    });
  return [...libraries, ...byHand.map((name) => plain(join(folder, name)))].map((one) => `${one}\n`).join("\n---\n\n");
}
