import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "THIRD-PARTY-BUNDLED.md");
const texts = join(root, "THIRD-PARTY-LICENSES.md");
const REPO = "https://github.com/rgment-dev/Tisty/blob/main";

const TABLE =
  "Tisty carries a modified table derived from it in `resources/brain/dictionary.tsv`, made by " +
  "`cargo run -p tisty-core --example dictionary` from `omw-es.xml` (sha256 " +
  "`9822d50707d3e3322e040a1f551996b0957d1d9c98e0a686dc04219c17656652`) and `omw-en.xml` (sha256 " +
  "`3ab4c3e4324a6d1676cf23ea3eafdd8f858f92969bf85108d049db6b7e4539bd`): each one-word Spanish lemma, " +
  "folded, beside the one-word English lemma it shares the most-used synsets with; a word written the " +
  "same in both languages is left out.";

const PRINCETON = `WordNet Release 3.0

This software and database is being provided to you, the LICENSEE, by Princeton University under the following license. By obtaining, using and/or copying this software and database, you agree that you have read, understood, and will comply with these terms and conditions.:

Permission to use, copy, modify and distribute this software and database and its documentation for any purpose and without fee or royalty is hereby granted, provided that you agree to comply with the following copyright notice and statements, including the disclaimer, and that the same appear on ALL copies of the software, database and documentation, including modifications that you make for internal use or for distribution.

WordNet 3.0 Copyright 2006 by Princeton University. All rights reserved.

THIS SOFTWARE AND DATABASE IS PROVIDED "AS IS" AND PRINCETON UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR IMPLIED. BY WAY OF EXAMPLE, BUT NOT LIMITATION, PRINCETON UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES OF MERCHANT- ABILITY OR FITNESS FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF THE LICENSED SOFTWARE, DATABASE OR DOCUMENTATION WILL NOT INFRINGE ANY THIRD PARTY PATENTS, COPYRIGHTS, TRADEMARKS OR OTHER RIGHTS.

The name of Princeton University or Princeton may not be used in advertising or publicity pertaining to distribution of the software and/or database. Title to copyright in this software, database and any associated documentation shall at all times remain with Princeton University and LICENSEE agrees to preserve same.`;

const DATA = [
  {
    name: "Multilingual Central Repository 3.0, Spanish (omw-es)",
    source: "https://github.com/omwn/omw-data/releases/tag/v2.0",
    version: "Open Multilingual Wordnet 2.0",
    licence: "CC-BY-3.0",
    said:
      "By Aitor Gonzalez-Agirre, Egoitz Laparra and German Rigau (GWC 2012), " +
      "https://adimen.si.ehu.es/web/MCR/, under the Creative Commons Attribution 3.0 Unported licence, " +
      `https://creativecommons.org/licenses/by/3.0/. ${TABLE} The authors do not endorse Tisty.`,
  },
  {
    name: "Princeton WordNet 3.0 (omw-en)",
    source: "https://wordnet.princeton.edu/",
    version: "Open Multilingual Wordnet 2.0",
    licence: "WordNet 3.0 License",
    said: `The English side of the same table, and how often each synset is used, come from it. ${TABLE} Its licence:\n\n${PRINCETON
      .split("\n")
      .map((line) => (line ? `> ${line}` : ">"))
      .join("\n")}`,
  },
];

const data = () =>
  DATA.map(
    (one) => `### [${one.name}](${one.source}) — ${one.licence}\n\n${one.version}. ${one.said}`,
  ).join("\n\n");

const placed = (from, name) => {
  for (let at = from; at.length >= root.length; at = dirname(at)) {
    const one = join(at, "node_modules", name);
    if (existsSync(join(one, "package.json"))) return realpathSync(one);
  }
  return null;
};

const manifest = (at) => JSON.parse(readFileSync(join(at, "package.json"), "utf8"));

const shipped = () => {
  const met = new Set();
  const seen = new Map();
  const visit = (at) => {
    if (met.has(at)) return;
    met.add(at);
    const one = manifest(at);
    // Pinned to an os or a cpu is a native binary, which a web bundle never carries.
    if (one.os || one.cpu) return;
    const key = `${one.name}@${one.version}`;
    if (at.includes("node_modules") && !seen.has(key)) {
      seen.set(key, { name: one.name, version: one.version ?? "?", licence: told(one), notice: noticed(at) });
    }
    for (const name of Object.keys({ ...one.dependencies, ...one.optionalDependencies, ...one.peerDependencies })) {
      if (one.peerDependenciesMeta?.[name]?.optional) continue;
      const next = placed(at, name);
      if (next) visit(next);
      else if (one.dependencies?.[name] && !one.optionalDependencies?.[name]) {
        throw new Error(`${name} is not installed, so its notice cannot be read: run pnpm install`);
      }
    }
  };
  const packages = join(root, "packages");
  const ours = readdirSync(packages).map((one) => join(packages, one));
  // A package gone from the branch leaves its ignored node_modules behind.
  for (const at of [join(root, "app"), ...ours]) if (existsSync(join(at, "package.json"))) visit(at);
  return seen;
};

const told = (pkg) =>
  typeof pkg.license === "string"
    ? pkg.license
    : (pkg.license?.type ?? pkg.licenses?.map((one) => one.type).join(" OR ") ?? "see the package");

const MIT = (who) => `MIT License

Copyright (c) ${who}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

const ISC = (who) => `ISC License

Copyright (c) ${who}

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.`;

const STANDARD = { MIT, ISC };

// Its name alone, with no address: `Ana <ana@example.com>` is Ana.
const nameIn = (author) => author.split("<").map((one, at) => (at === 0 ? one : one.split(">").slice(1).join(">")).trim()).join("");

const authored = (pkg) => {
  const who = typeof pkg.author === "string" ? pkg.author : pkg.author?.name;
  const named = who ?? pkg.contributors?.[0]?.name ?? pkg.maintainers?.[0]?.name;
  return named ? nameIn(named) : null;
};

const homed = (pkg) => {
  const at = pkg.repository?.url ?? pkg.repository ?? pkg.homepage;
  if (typeof at !== "string") return null;
  return at
    .replace(/^git\+/, "")
    .replace(/^git:\/\//, "https://")
    .replace(/^git@github\.com:/, "https://github.com/")
    .replace(/^git\+ssh:\/\/git@/, "https://")
    .replace(/\.git$/, "");
};

const drafted = (pkg, licence) => {
  const make = STANDARD[licence];
  if (!make) return null;
  const who = authored(pkg);
  const at = homed(pkg);
  const said = make(who ?? `the ${pkg.name} authors`);
  const from = at ? `\n\nThe package ships no licence file. Its text is at ${at}` : "";
  return `${said}${from}`;
};

const noticed = (at) => {
  if (!existsSync(at)) return null;
  const named = readdirSync(at).find((one) => /^(licen[cs]e|copying)/i.test(one));
  if (named) {
    const said = readFileSync(join(at, named), "utf8").trim();
    return said.length > 4000 ? `${said.slice(0, 4000)}\n…` : said;
  }
  const where = join(at, "package.json");
  if (!existsSync(where)) return null;
  const pkg = JSON.parse(readFileSync(where, "utf8"));
  return drafted(pkg, told(pkg));
};

// What ships is the union of every build, so the list is the same whichever machine writes it.
const SHIPPED = ["x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin"];

const crates = () => {
  const seen = new Map();
  for (const triple of SHIPPED) {
    const said = execFileSync(
      "cargo",
      [
        "tree",
        "--locked",
        "--workspace",
        "--exclude",
        "tisty-check-plugin",
        "--edges",
        "normal,no-proc-macro",
        "--target",
        triple,
        "--prefix",
        "none",
        "--format",
        "{p}|{l}",
      ],
      { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
    );
    for (const line of said.split(/\r?\n/)) {
      const [named, licence] = line.replace(/ \(\*\)$/, "").split("|");
      const [name, version, ...from] = (named ?? "").split(" ");
      if (!version?.startsWith("v") || /^\((\/|[A-Za-z]:[\\/]|\\\\)/.test(from.join(" "))) continue;
      const bare = version.slice(1);
      seen.set(`${name}@${bare}`, {
        name,
        version: bare,
        licence: licence?.trim() || "see the crate",
      });
    }
  }
  return seen;
};

const BSD3 = (who) => `BSD 3-Clause License

Copyright (c) ${who}

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.`;

const asWritten = (text) => text.replace(/\r\n/g, "\n");

const offered = (licence) =>
  String(licence)
    .toUpperCase()
    .split(/[()\s/]+|\bOR\b|\bAND\b/)
    .filter(Boolean);

const canonical = (spdx) =>
  asWritten(readFileSync(join(root, "scripts", "licences", `${spdx}.txt`), "utf8")).trim();

const manifests = () => {
  const said = execFileSync("cargo", ["metadata", "--format-version", "1", "--locked"], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  return new Map(JSON.parse(said).packages.map((one) => [`${one.name}@${one.version}`, one]));
};

const filesIn = (at, pattern) =>
  existsSync(at) && statSync(at).isDirectory()
    ? readdirSync(at)
        .filter((one) => pattern.test(one) && statSync(join(at, one)).isFile())
        .map((one) => join(at, one))
    : [];

const carried = (pkg) => {
  const at = dirname(pkg.manifest_path);
  const found = new Set([
    ...filesIn(at, /^(licen[cs]e|copying|notice)/i).filter((one) => !/\.spdx$/i.test(one)),
    ...filesIn(join(at, "LICENSES"), /./),
  ]);
  if (pkg.license_file && existsSync(join(at, pkg.license_file))) {
    found.add(join(at, pkg.license_file));
  }
  return [...found]
    .map((one) => [one.slice(at.length), one])
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([, one]) => asWritten(readFileSync(one, "utf8")).trim());
};

const holderOf = (pkg) =>
  pkg.authors?.length
    ? pkg.authors.join(", ")
    : `the ${pkg.name} authors (${pkg.repository ?? `https://crates.io/crates/${pkg.name}`})`;

const chosenFrom = (pkg, choice) => {
  const parts = offered(choice);
  if (parts.includes("APACHE-2.0")) return canonical("Apache-2.0");
  if (parts.includes("BSL-1.0")) return canonical("BSL-1.0");
  if (parts.includes("MIT")) return MIT(holderOf(pkg));
  if (parts.includes("BSD-3-CLAUSE")) return BSD3(holderOf(pkg));
  if (parts.includes("ISC")) return ISC(holderOf(pkg));
  if (parts.includes("CC0-1.0")) return canonical("CC0-1.0");
  return null;
};

const draftedFor = (pkg) => {
  const owed = String(pkg.license ?? "")
    .split(/\bAND\b/i)
    .map((one) => one.replace(/^[\s(]+|[\s)]+$/g, ""))
    .filter(Boolean);
  if (owed.length === 0) return null;
  const all = owed.map((one) => chosenFrom(pkg, one));
  return all.every(Boolean) ? all : null;
};

const fenced = (text) => {
  const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  const fence = "`".repeat(Math.max(3, longest + 1));
  return `${fence}text\n${text}\n${fence}`;
};

const inOrder = (a, b) =>
  a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en", { numeric: true });

const listed = (seen) =>
  [...seen.entries()]
    .sort(
      ([a, one], [b, two]) =>
        (one.name ?? a).localeCompare(two.name ?? b, "en") ||
        one.version.localeCompare(two.version, "en", { numeric: true }),
    )
    .map(([key, one]) => `| \`${one.name ?? key}\` | ${one.version} | ${one.licence} |`)
    .join("\n");

const js = shipped();
const rs = crates();

const kept = [...js.values()]
  .filter((one) => one.notice)
  .sort(inOrder)
  .map((one) => `### \`${one.name}\` — ${one.licence}\n\n\`\`\`text\n${one.notice}\n\`\`\``)
  .join("\n\n");

const named = (all) => all.map((one) => `\`${one.name}\` ${one.version}`).join(", ");

const known = manifests();
const byText = new Map();
const bare = [];
for (const one of [...rs.values()].sort(inOrder)) {
  const pkg = known.get(`${one.name}@${one.version}`);
  const read = pkg ? carried(pkg) : [];
  const draft = pkg && read.length === 0 ? draftedFor(pkg) : null;
  const all = read.length > 0 ? read : (draft ?? []);
  if (all.length === 0) bare.push(`${one.name}@${one.version} (${one.licence})`);
  for (const text of all) {
    const key = createHash("sha256").update(text).digest("hex");
    if (!byText.has(key)) byText.set(key, { text, carriedBy: [], writtenFor: [] });
    const entry = byText.get(key);
    const list = draft ? entry.writtenFor : entry.carriedBy;
    if (!list.includes(one)) list.push(one);
  }
}

if (bare.length > 0) {
  console.error(`no licence text could be read or written out for ${bare.join(", ")}`);
  process.exit(1);
}

const credited = (entry) =>
  [
    entry.carriedBy.length > 0 ? `Carried by ${named(entry.carriedBy)}.` : null,
    entry.writtenFor.length > 0
      ? `Written out for ${named(entry.writtenFor)}, from the licence the manifest declares: the crate ships no licence file.`
      : null,
  ]
    .filter(Boolean)
    .join(" ");

const written = [...byText.values()]
  .map((entry, at) => `## Text ${at + 1}\n\n${credited(entry)}\n\n${fenced(entry.text)}`)
  .join("\n\n");

writeFileSync(
  out,
  asWritten(`# Third-party notices — what ships inside Tisty

<!-- Written by \`pnpm run notices\`. Do not edit by hand. -->

Tisty is AGPL-3.0-only. The binary carries the work below, each under its own
licence. Anything copied into Tisty's own source rather than bundled is in
[THIRD-PARTY.md](${REPO}/THIRD-PARTY.md) instead.

The crates are named with the licence each one declares; the licence texts they
carry are in [THIRD-PARTY-LICENSES.md](${REPO}/THIRD-PARTY-LICENSES.md), each
written once with the crates that carry it.

## In the window (${js.size} packages)

| Package | Version | Licence |
| --- | --- | --- |
${listed(js)}

## In the core (${rs.size} crates)

| Crate | Version | Licence |
| --- | --- | --- |
${listed(rs)}

## Data (${DATA.length})

${data()}

## The notices themselves

${kept}
`),
);

writeFileSync(
  texts,
  asWritten(`# Licence texts — what the crates inside Tisty carry

<!-- Written by \`pnpm run notices\`. Do not edit by hand. -->

The licence texts of the ${rs.size} crates named in
[THIRD-PARTY-BUNDLED.md](${REPO}/THIRD-PARTY-BUNDLED.md), each written once with
the crates that carry it: ${byText.size} texts. A text is read in full from the
crate as it is published, from its licence, copying and notice files and its
LICENSES folder. A crate that publishes none gets the licence its manifest
declares, Apache-2.0 first where it is offered, with the holders its manifest
names.

${written}
`),
);

console.log(`${js.size} packages, ${rs.size} crates, ${byText.size} licence texts -> ${out}, ${texts}`);
