import { readdirSync, readFileSync, statSync } from "node:fs";
import { inside } from "./reading.mjs";

const LICENCE = /^(?:licen[cs]e|copying)/i;
const CODE = /\.(?:[cm]?[jt]s|json)$/i;
// What a licence may ask to go with it: Apache's notice, and the terms of ART beside MIT or another.
const BESIDE = /^(?:notice(?:\.(?:md|txt))?|art\.md)$/i;

const NAME = String.raw`(?:@[^\\/:]+/)?[^\\/:@.][^\\/:]*`;
const INSTALLED = new RegExp(`^node_modules/${NAME}(?:/node_modules/${NAME})*$`);

const plain = (folder, name) => readFileSync(inside(folder, name), "utf8").replaceAll("\r\n", "\n").trim();

/// The licences of what the package carries: of each library, and of what was copied into the code, from each `*-notice.txt`.
export function noticesOf(folder) {
  const byHand = readdirSync(folder).filter((name) => name.endsWith("-notice.txt")).sort();
  const lock = JSON.parse(plain(folder, "package-lock.json"));
  const libraries = Object.entries(lock.packages)
    .filter(([path, one]) => path && !one.dev && !one.link)
    .map(([path, { version }]) => ({ path, version, name: path.replace(/^.*node_modules\//, "") }))
    .sort((one, other) => (one.name < other.name ? -1 : 1))
    .flatMap(({ path, version, name }) => {
      if (!INSTALLED.test(path)) throw new Error(`package-lock.json names ${path}, which is not a package in node_modules/`);
      const names = readdirSync(inside(folder, path)).filter((one) => !CODE.test(one)).sort();
      const filesOf = (kind) => names.filter((one) => kind.test(one) && statSync(inside(folder, `${path}/${one}`)).isFile());
      const licences = filesOf(LICENCE);
      const texts = [...licences, ...filesOf(BESIDE)].map((one) => plain(folder, `${path}/${one}`));
      if (licences.length > 0) return [[`${name} ${version}`, ...texts].join("\n\n")];
      const mine = `${name.replace("/", "-")}-notice.txt`;
      if (byHand.includes(mine)) return [];
      throw new Error(`${name} ships no licence file to carry: write its licence in ${mine}`);
    });
  return [...libraries, ...byHand.map((name) => plain(folder, name))].map((one) => `${one}\n`).join("\n---\n\n");
}
