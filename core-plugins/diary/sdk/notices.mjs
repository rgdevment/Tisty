import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const LICENCE = /^(?:licen[cs]e|copying)/i;
const CODE = /\.(?:[cm]?[jt]s|json)$/i;
// What a licence may ask to go with it: Apache's notice, and the terms of ART beside MIT or another.
const BESIDE = /^(?:notice(?:\.(?:md|txt))?|art\.md)$/i;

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
      const files = readdirSync(join(folder, path), { withFileTypes: true }).filter((one) => one.isFile() && !CODE.test(one.name)).map((one) => one.name).sort();
      const licences = files.filter((one) => LICENCE.test(one));
      const texts = [...licences, ...files.filter((one) => BESIDE.test(one))].map((one) => plain(join(folder, path, one)));
      if (licences.length > 0) return [[`${name} ${version}`, ...texts].join("\n\n")];
      const mine = `${name.replace("/", "-")}-notice.txt`;
      if (byHand.includes(mine)) return [];
      throw new Error(`${name} ships no licence file to carry: write its licence in ${mine}`);
    });
  return [...libraries, ...byHand.map((name) => plain(join(folder, name)))].map((one) => `${one}\n`).join("\n---\n\n");
}
