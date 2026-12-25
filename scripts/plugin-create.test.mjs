import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { amiss } from "../templates/create/create.mjs";
import { touched } from "../templates/plugin/sdk/kit.mjs";
import { startOf } from "./plugin-kit.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), "plugin-create-"));
const creator = join(scratch, "creator");
after(() => rmSync(scratch, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }));

const create = (...args) => spawnSync(process.execPath, [join(creator, "create.mjs"), ...args], { cwd: scratch, encoding: "utf8", input: "" });
const json = (folder, name) => JSON.parse(readFileSync(join(scratch, folder, name), "utf8"));
const text = (folder, name) => readFileSync(join(scratch, folder, name), "utf8");

before(() => {
  const said = spawnSync(process.execPath, [join(ROOT, "scripts", "plugin-kit.mjs"), "--create", creator], { encoding: "utf8" });
  assert.equal(said.status, 0, said.stderr);
});

test("the package carries the command and the template whole, with nothing installed or built", () => {
  assert.deepEqual(readdirSync(creator).sort(), ["LICENSE", "README.md", "create.mjs", "diary", "package.json", "plugin"]);
  for (const start of ["plugin", "diary"]) {
    assert.deepEqual(touched(join(creator, start, "sdk")), []);
    assert.ok(!existsSync(join(creator, start, "node_modules")));
    assert.ok(!existsSync(join(creator, start, "package")));
  }
  const packed = spawnSync("npm pack --dry-run --json", { cwd: creator, encoding: "utf8", shell: true });
  const names = JSON.parse(packed.stdout)[0].files.map(({ path }) => path);
  const wanted = readdirSync(creator, { recursive: true, withFileTypes: true }).filter((one) => one.isFile());
  assert.equal(names.length, wanted.length, "npm leaves a file out");
});

test("a new plugin has its names, its author and its page wherever they are said", () => {
  const said = create("my-plugin", "--name", 'My "plug"in', "--author", "Ana", "--github", "ana");
  assert.equal(said.status, 0, said.stderr);
  const manifest = json("my-plugin", "manifest.json");
  assert.deepEqual([manifest.id, manifest.name], ["my-plugin", 'My "plug"in']);
  assert.deepEqual(manifest.author, { name: "Ana", url: "https://github.com/ana" });
  assert.equal(manifest.repository, "https://github.com/ana/my-plugin");
  assert.equal(json("my-plugin", "package.json").name, "tisty-plugin-my-plugin");
  assert.equal(json("my-plugin", "package-lock.json").packages[""].name, "tisty-plugin-my-plugin");
  for (const language of ["en", "es", "fr"]) assert.equal(json("my-plugin", `locales/${language}.json`).name, 'My "plug"in');
  assert.match(text("my-plugin", "LICENSE"), /Copyright \(c\) \d{4} Ana\n/);
  assert.match(text("my-plugin", "README.md"), /^# My "plug"in\n/);
  assert.match(text("my-plugin", ".gitignore"), /node_modules/);
  assert.equal(text("my-plugin", ".gitattributes"), "* text=auto eol=lf\n");
  assert.ok(text("my-plugin", "CHANGELOG.md").includes(`\n## ${manifest.version}\n`));
  assert.deepEqual(touched(join(scratch, "my-plugin", "sdk")), []);
  assert.doesNotMatch(said.stdout, /Left for you/);
});

test("a plugin that starts from the Diary is the author's, works on the person's diary and keeps the notice MIT asks for", () => {
  const said = create("my-diary", "--from", "diary", "--name", 'My "days"', "--author", "Ana", "--github", "ana");
  assert.equal(said.status, 0, said.stderr);
  const [manifest, npm, lock] = ["manifest.json", "package.json", "package-lock.json"].map((name) => json("my-diary", name));
  assert.deepEqual([manifest.id, manifest.name, manifest.contributes.captures[0].title], ["my-diary", 'My "days"', 'My "days"']);
  assert.deepEqual([manifest.author, manifest.repository], [{ name: "Ana", url: "https://github.com/ana" }, "https://github.com/ana/my-diary"]);
  assert.equal(manifest.contributes.sheets[0].kind, "diary");
  assert.deepEqual(manifest.permissions.filter(({ kind }) => kind).map(({ kind }) => kind), ["diary", "diary", "diary"]);
  assert.match(text("my-diary", "src/api/diary.ts"), /kind: "diary"/);
  for (const one of [npm, lock, lock.packages[""]]) assert.deepEqual([one.name, one.version], ["tisty-plugin-my-diary", manifest.version]);
  assert.deepEqual(npm.scripts, JSON.parse(readFileSync(join(creator, "plugin", "package.json"), "utf8")).scripts);
  for (const language of ["en", "es", "fr"]) {
    const { name, captures } = json("my-diary", `locales/${language}.json`);
    assert.deepEqual([name, captures.day.title], ['My "days"', 'My "days"'], language);
  }
  const whys = [manifest.permissions.find(({ id }) => id === "ui.capture").why, ...["es", "fr"].map((one) => json("my-diary", `locales/${one}.json`).permissions["ui.capture"])];
  for (const why of whys) assert.ok(why.includes('My "days"'), why);
  assert.match(text("my-diary", "LICENSE"), /Copyright \(c\) \d{4} Ana\nCopyright \(c\) 2026 Mario Hidalgo García \(rgment-dev\)\. Subject to AI Reciprocity Terms 1\.0 in ART\.md\.\n/);
  const given = JSON.parse(readFileSync(join(ROOT, "core-plugins/diary/manifest.json"), "utf8"));
  assert.equal(manifest.license, given.license);
  assert.equal(text("my-diary", "ART.md"), readFileSync(join(ROOT, "core-plugins/diary/ART.md"), "utf8").replaceAll("\r\n", "\n"));
  for (const one of [manifest, ...["en", "es", "fr"].map((tongue) => json("my-diary", `locales/${tongue}.json`))])
    if (one.about) assert.doesNotMatch(one.about, /\b(?:Diary|Diario|Journal)\b/);
  assert.match(text("my-diary", "README.md"), /^# My "days"\n/);
  assert.match(text("my-diary", ".gitignore"), /node_modules/);
  assert.equal(text("my-diary", ".gitattributes"), "* text=auto eol=lf\n");
  assert.equal(text("my-diary", "CHANGELOG.md"), readFileSync(join(ROOT, "templates/plugin/CHANGELOG.md"), "utf8").replaceAll("\r\n", "\n"));
  assert.ok(existsSync(join(scratch, "my-diary", ".github", "workflows")));
  const own = readdirSync(join(scratch, "my-diary"), { recursive: true, withFileTypes: true }).filter((one) => one.isFile() && !/[\\/]sdk$/.test(one.parentPath) && one.name !== "LICENSE");
  for (const one of own) assert.doesNotMatch(readFileSync(join(one.parentPath, one.name), "utf8"), /rgdevment|Mario Hidalgo|github\.com\/rgment|\bofficial\b/i, one.name);
});

test("a Diary that no longer says something of its owner once is not given away with it", () => {
  const files = (folder) => Object.fromEntries(["manifest.json", "package.json", "package-lock.json", "LICENSE"].map((name) => [name, readFileSync(join(ROOT, folder, name), "utf8")]));
  const [diary, template] = [files("core-plugins/diary"), files("templates/plugin")];
  assert.throws(() => startOf({ ...diary, LICENSE: "MIT" }, template), /LICENSE has to say Copyright \(c\) {2}once/);
});

test("with the folder alone, it takes the name from it and says what is left to fill in", () => {
  const said = create("other-plugin", "--author", "Ana");
  assert.equal(said.status, 0, said.stderr);
  assert.equal(json("other-plugin", "manifest.json").name, "Other plugin");
  assert.match(said.stdout, /Left for you: your page and your repository, in manifest\.json/);
});

test("a folder with a space in its path is told so that it can be pasted, and a blank name is no name", () => {
  const said = create("of mine/spaced-plugin", "--author", "  ", "--name", " Mine ");
  assert.equal(said.status, 0, said.stderr);
  assert.match(said.stdout, /cd "of mine\/spaced-plugin"\n/);
  assert.match(said.stdout, /Left for you: your name/);
  const { name, author } = json("of mine/spaced-plugin", "manifest.json");
  assert.deepEqual([name, author.name], ["Mine", "Your name"]);
});

test("a folder with something in it, a bad id and a bad user write nothing", () => {
  mkdirSync(join(scratch, "taken"));
  writeFileSync(join(scratch, "taken", "mine.txt"), "mine");
  for (const [args, why] of [
    [["taken"], /is not empty, and nothing was written/],
    [["My_Plugin"], /cannot be the id of a plugin/],
    [["diary"], /is the id of a plugin of Tisty/],
    [["good-one", "--github", "https://github.com/ana"], /is no user of GitHub/],
    [["good-one", "--name", "a".repeat(61)], /60 characters at most/],
    [["good-one", "--author", "a".repeat(61)], /60 characters at most/],
    [["tisty-notes"], /is the id of a plugin of Tisty/],
    [["good-one", "--from", "ideas"], /there is no "ideas" to start from: diary/],
    [["good-one", "--from", "../plugin"], /there is no "\.\.\/plugin" to start from: diary/],
    [["good-one", "--from", "plugin"], /there is no "plugin" to start from: diary/],
    [["diary", "--from", "diary"], /is the id of a plugin of Tisty/],
    [[], /npm create tisty-plugin <folder>/],
    [["one", "two"], /npm create tisty-plugin <folder>/],
  ]) {
    const said = create(...args);
    assert.equal(said.status, 1, args.join(" "));
    assert.match(said.stderr, why);
  }
  assert.deepEqual(readdirSync(join(scratch, "taken")), ["mine.txt"]);
  for (const name of ["My_Plugin", "diary", "good-one"]) assert.ok(!existsSync(join(scratch, name)), name);
});

const NONE = { reserved: [], reserved_prefix: "tisty-" };

test("an id is held to what Tisty takes", () => {
  for (const id of ["abc", "my-plugin", "a1-2b", "a".repeat(40)]) assert.equal(amiss(id, NONE), null, id);
  for (const id of ["ab", "1abc", "-abc", "abc-", "a--b", "Abc", "a.b", "", "a".repeat(41)]) assert.ok(amiss(id, NONE), id);
});

test("an id of Tisty's own, by its name or how it starts, is taken by nobody else and a code language is", () => {
  assert.ok(amiss("diary", { ...NONE, reserved: ["diary"] }));
  assert.ok(amiss("tisty-notes", NONE));
  assert.equal(amiss("python", NONE), null);
});
