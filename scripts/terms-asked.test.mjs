import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { asked, patient } from "./terms-asked.mjs";

const at = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
const said = (body, status = 200) => ({ ok: status === 200, status, json: async () => body });
const file = (filename, more = {}) => ({ filename, status: "added", ...more });
const TWO = [file("community-plugins/ana/chess/manifest.json"), file("community-plugins/ana/chess/source.json")];

const github = (files, { count = files.length, status = 200 } = {}) => (path) => {
  if (!path.includes("/files?")) return said({ changed_files: count }, status);
  const page = Number(new URL(`https://x/${path}`).searchParams.get("page"));
  return said(files.slice((page - 1) * 100, page * 100));
};

for (const [name, get, terms] of [
  ["a new plugin", github(TWO), "plugin"],
  ["a new version of one", github(TWO.map((one) => ({ ...one, status: "modified" }))), "plugin"],
  ["a plugin and code of Tisty", github([...TWO, file("app/src/x.ts")]), "cla"],
  ["another file in the folder of the plugin", github([TWO[0], file("community-plugins/ana/chess/view.js")]), "cla"],
  ["its two files and one more", github([...TWO, file("community-plugins/ana/chess/README.md")]), "cla"],
  ["only the commit of a plugin", github([file("community-plugins/ana/chess/source.json", { status: "modified" })]), "plugin"],
  ["two plugins", github([...TWO, file("community-plugins/ana/go/manifest.json")]), "cla"],
  ["code of Tisty moved into the folder of a plugin", github([file("community-plugins/ana/chess/source.json", { status: "renamed", previous_filename: "app/x.ts" })]), "cla"],
  ["the page of the folder", github([file("community-plugins/README.md", { status: "modified" })]), "cla"],
  ["a plugin taken out", github(TWO.map((one) => ({ ...one, status: "removed" }))), "cla"],
  ["nothing", github([]), "cla"],
]) {
  test(`it is signed under the ${terms === "plugin" ? "terms of a plugin" : "CLA"}: ${name}`, async () => {
    assert.equal(await asked(get, "rgment-dev/Tisty", 9), terms);
  });
}

for (const [name, get] of [
  ["does not list them whole", github(TWO.slice(1), { count: 2 })],
  ["does not answer", github(TWO, { status: 502 })],
]) {
  test(`no terms are guessed when GitHub ${name}`, () => assert.rejects(asked(get, "rgment-dev/Tisty", 9), /GitHub/));
}

test("a failure of GitHub that passes loses no signature, and one that stays is told", async () => {
  const failing = (times) => {
    let asks = 0;
    return async (path) => {
      asks += 1;
      if (asks === 1 && times > 0) throw new Error("no connection");
      return asks <= times ? said({}, 502) : github(TWO)(path);
    };
  };
  assert.equal(await asked(patient(failing(2), [0, 0]), "rgment-dev/Tisty", 9), "plugin");
  await assert.rejects(asked(patient(failing(9), [0, 0]), "rgment-dev/Tisty", 9), /502/);
});

const flat = (path) => at(path).replace(/\s+/g, " ");
const CLA = flat(".github/workflows/cla.yml");
// GitHub's `a && b || c`, with text for b and c.
const choice = (key) => new RegExp(` ${key}: [^$]*\\$\\{\\{ needs\\.terms\\.outputs\\.asked == 'plugin' && '([^']+)' \\|\\| '([^']+)' \\}\\}`).exec(CLA)?.slice(1);

test("each document gives the very sentence that signs it, and a comment with either is read", () => {
  for (const [nth, name] of ["PLUGIN_TERMS.md", "CLA.md"].entries()) {
    const phrase = choice("sign-phrase")[nth];
    assert.equal(choice("document-path")[nth], name);
    assert.equal(choice("document-url")[nth], name);
    assert.ok(at(name).replaceAll("\r", "").includes(`\n\`\`\`text\n${phrase}\n\`\`\`\n`), name);
    assert.ok(CLA.includes(`contains(github.event.comment.body, '${phrase}')`), name);
    assert.match(flat(name), /version \d+(?:\.\d+)+/, name);
  }
});

test("neither is recorded with the other, and both are asked again when they change", () => {
  assert.ok(CLA.includes(" project: ${{ needs.terms.outputs.asked == 'plugin' && 'tisty-plugins' || needs.terms.outputs.asked == 'cla' && 'tisty' || 'terms-not-read' }} "));
  assert.match(flat(".github/workflows/cla-recheck.yml"), /paths: \[CLA\.md, PLUGIN_TERMS\.md\]/);
  for (const key of ["not-signed-message", "all-signed-message"]) assert.equal(choice(key)?.length, 2, key);
});

test("the check main requires keeps its name, and is never skipped when the terms could not be read", () => {
  assert.match(CLA, / cla: name: Check CLA signature needs: terms (?:# [^$]*)?if: \$\{\{ !cancelled\(\) \}\} permissions:/);
});
