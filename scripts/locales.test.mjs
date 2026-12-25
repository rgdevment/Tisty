import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { check, report } from "./locales.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const fixtures = join(here, "fixtures", "locales");
const caseDir = (name) => join(fixtures, name, "locales");
const run = (name, options) => check(caseDir(name), options);

test("a complete set of translations has no errors", () => {
  const { errors } = run("valid");
  assert.deepEqual(errors, []);
});

test("invalid JSON is reported with its line", () => {
  const { errors } = run("bad-json");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 4: this is not valid JSON/);
});

test("a key written twice in one object is an error, and the same key in two objects is not", () => {
  const { errors } = run("repeated-key");
  assert.deepEqual(errors, [
    'locales/fr/app/x.json line 5: "diary.title" is written twice, so only the last one is used. Remove one, or give it another key.',
  ]);
});

test("a folder without meta.json is an error", () => {
  const { errors } = run("no-meta");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr: meta\.json is missing/);
});

test("a meta.json without a name is an error", () => {
  const { errors } = run("meta-no-name");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/meta\.json: there is no "name"/);
});

test("a file missing next to English is an error", () => {
  const { errors } = run("missing-file");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/shell\/y\.json: this file is missing/);
});

test("a file English does not have is an error in app and shell", () => {
  const { errors } = run("extra-file");
  assert.equal(errors.length, 2);
  assert.match(errors[0], /^locales\/fr\/app\/extra\.json: this file does not exist in English/);
  assert.match(errors[1], /^locales\/fr\/shell\/more\.json: this file does not exist in English/);
});

test("a key English does not have is an error with its line", () => {
  const { errors } = run("unknown-key");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 3: "bogus" does not exist in English/);
});

test("a swapped variable names both spellings", () => {
  const { errors } = run("var-swapped");
  assert.deepEqual(errors, [
    "locales/fr/app/x.json line 2: the text uses {{nmae}}, but English uses {{name}}. Copy the word between the double braces exactly.",
  ]);
});

test("a missing variable is an error", () => {
  const { errors } = run("var-missing");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /line 2: the text of "greet" is missing \{\{name\}\}/);
});

test("an extra variable is an error", () => {
  const { errors } = run("var-extra");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /line 2: the text of "greet" uses \{\{other\}\}, which English does not have/);
});

test("plural forms compare against the other form and may drop the count", () => {
  const { errors } = run("plural-ok");
  assert.deepEqual(errors, []);
});

test("a wrong variable in a plural key is an error", () => {
  const { errors } = run("plural-bad-var");
  assert.equal(errors.length, 2);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 2: the text uses \{\{cnt\}\}, but English uses \{\{count\}\}/);
  assert.match(errors[1], /^locales\/ru\/app\/x\.json line 2: the text of "tasks_few" uses \{\{nmae\}\}, which English does not have/);
});

test("values that are not text are errors", () => {
  const { errors } = run("non-string");
  assert.equal(errors.length, 4);
  assert.match(errors[0], /line 2: "title" must be plain text between double quotes, not a number/);
  assert.match(errors[1], /line 3: "list" must be plain text between double quotes, not a list/);
  assert.match(errors[2], /line 5: "group.count" must be plain text between double quotes, not a number/);
  assert.match(errors[3], /line 7: "tasks_one" must be plain text between double quotes, not empty/);
});

test("folder names that are not language codes are errors", () => {
  const { errors } = run("bad-codes");
  assert.equal(errors.length, 2);
  assert.ok(errors.some((line) => line.startsWith('locales/english: "english" is not a valid language code')));
  assert.ok(errors.some((line) => line.startsWith('locales/EN_us: "EN_us" is not a valid language code')));
});

test("es-CL, zh-Hant and pt-BR are valid codes", () => {
  assert.deepEqual(run("good-codes").errors, []);
});

test("a regional variant left as {} falls back to its parent", () => {
  const { errors, coverage } = run("regional");
  assert.deepEqual(errors, []);
  assert.equal(coverage.pt.percent, 60);
  assert.equal(coverage["pt-BR"].percent, 60);
  assert.equal(coverage["pt-BR"].done, 3);
  assert.deepEqual(coverage["pt-BR"].parents, ["pt"]);
});

test("missing keys are warnings with the percentage per language and file", () => {
  const { errors, warnings, coverage } = run("warnings");
  assert.deepEqual(errors, []);
  assert.equal(coverage.fr.percent, 40);
  assert.equal(coverage.fr.done, 2);
  assert.equal(coverage.fr.total, 5);
  assert.equal(warnings.length, 2);
  assert.match(warnings[0], /^locales\/fr\/app\/x\.json: 50% translated \(2 of 4\)\. Not translated yet: tasks_one, tasks_other\./);
  assert.match(warnings[1], /^locales\/fr\/shell\/y\.json: 0% translated \(0 of 1\)\. Not translated yet: ok\./);
});

test("--lang keeps only that language's problems", () => {
  const all = run("multi");
  assert.equal(all.errors.length, 2);
  const only = run("multi", { lang: "de" });
  assert.equal(only.errors.length, 1);
  assert.match(only.errors[0], /^locales\/de\/app\/x\.json/);
  assert.deepEqual(Object.keys(only.coverage), ["de"]);
});

test("an unknown --lang folder is an error", () => {
  const { errors } = run("valid", { lang: "xx" });
  assert.deepEqual(errors, ['locales/xx: there is no folder for the language "xx".']);
});

test("a custom label prefixes every message", () => {
  const { errors } = run("unknown-key", { label: "l10n" });
  assert.match(errors[0], /^l10n\/fr\/app\/x\.json line 3:/);
});

test("the report lists coverage, warnings and errors", () => {
  assert.match(report(run("valid")), /No errors in the translations\./);
  const text = report(run("unknown-key"));
  assert.match(text, /Errors \(1\)\. These must be fixed:/);
  assert.match(text, /fr: \d+% translated/);
});

const cli = (name, ...args) =>
  spawnSync(process.execPath, [join(here, "locales.mjs"), "--root", join(fixtures, name), ...args], { encoding: "utf8", cwd: resolve(here, "..") });

test("the command exits 0 on valid translations", () => {
  const result = cli("valid");
  assert.equal(result.status, 0);
  assert.match(result.stdout, /No errors in the translations\./);
});

test("the command exits 1 and prints the line of an error", () => {
  const result = cli("cli-error");
  assert.equal(result.status, 1);
  assert.match(result.stdout, /locales\/fr\/app\/tips\.json line 3: "extra" does not exist in English/);
});

test("the command takes --lang", () => {
  assert.equal(cli("multi", "--lang", "fr").status, 1);
  assert.equal(cli("valid", "--lang", "xx").status, 1);
  assert.equal(cli("valid", "--lang").status, 2);
});

const tmpRoot = (files) => {
  const root = mkdtempSync(join(tmpdir(), "locales-"));
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, "locales", path)), { recursive: true });
    if (content !== null) writeFileSync(join(root, "locales", path), content);
  }
  return join(root, "locales");
};
const metas = { "en/meta.json": '{"name":"English"}', "fr/meta.json": '{"name":"Français"}' };

test("a key named like an object method is just an unknown key", () => {
  const dir = tmpRoot({ ...metas, "en/app/x.json": '{"a":"x"}', "fr/app/x.json": '{"constructor":"y"}' });
  const { errors } = check(dir);
  assert.equal(errors.length, 1);
  assert.match(errors[0], /"constructor" does not exist in English/);
});

test("a folder inside app/ is reported instead of crashing", () => {
  const dir = tmpRoot({ ...metas, "en/app/x.json": '{"a":"x"}', "en/app/sub/y.json": "{}", "fr/app/x.json": '{"a":"y"}' });
  assert.match(check(dir).errors[0], /app\/sub: this file does not exist in English/);
});

test("broken English is reported even when one language is checked", () => {
  const dir = tmpRoot({ ...metas, "en/app/x.json": "{bad", "fr/app/x.json": "{}" });
  assert.match(check(dir, { lang: "fr" }).errors[0], /locales\/en\/app\/x\.json line 1/);
});

test("a language with only the other form is not missing the one form", () => {
  const dir = tmpRoot({ ...metas, "en/app/x.json": '{"t_one":"a","t_other":"{{count}} b"}', "fr/app/x.json": '{"t_other":"{{count}} c"}' });
  const result = check(dir);
  assert.deepEqual(result.errors, []);
  assert.equal(result.coverage.fr.percent, 100);
});

test("--root without a value exits 2", () => {
  assert.equal(spawnSync(process.execPath, [join(here, "locales.mjs"), "--root"], { encoding: "utf8" }).status, 2);
});

test("a language folder named like an object member does not crash", () => {
  const dir = tmpRoot({ ...metas, "en/app/x.json": '{"a":"x"}', "constructor/meta.json": '{"name":"C"}', "constructor/app/x.json": "{}" });
  assert.ok(check(dir).errors.some((line) => line.includes("locales/constructor")));
});

test("a nested file mixed with flat keys is valid", () => {
  assert.deepEqual(run("nested-valid").errors, []);
});

test("a nested key English does not have is named by its dotted path and its line", () => {
  const { errors } = run("nested-unknown-key");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 5: "diary\.extra" does not exist in English/);
});

test("a nested variable mismatch is reported on the leaf's line", () => {
  const { errors } = run("nested-var");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 4: the text uses \{\{dya\}\}, but English uses \{\{day\}\}/);
});

test("a nested plural suffix compares against the other form", () => {
  assert.deepEqual(run("nested-plural").errors, []);
});

test("missing nested keys are a warning counted by leaves", () => {
  const { errors, warnings, coverage } = run("nested-missing");
  assert.deepEqual(errors, []);
  assert.equal(coverage.fr.total, 5);
  assert.equal(coverage.fr.done, 3);
  assert.equal(coverage.fr.percent, 60);
  assert.match(warnings[0], /^locales\/fr\/app\/x\.json: 50% translated \(2 of 4\)\. Not translated yet: diary\.tasks_one, diary\.tasks_other\./);
});

test("the same leaf name in two groups reports the line of the right one", () => {
  const { errors } = run("nested-same-leaf");
  assert.equal(errors.length, 1);
  assert.match(errors[0], /^locales\/fr\/app\/x\.json line 6: the text uses \{\{m\}\}, but English uses \{\{n\}\}/);
});
