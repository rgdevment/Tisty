import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { amiss } from "../npm/create-plugin/create.mjs";
import { touched } from "../npm/create-plugin/template/sdk/kit.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), "plugin-create-"));
const creator = join(ROOT, "npm/create-plugin");
after(() => rmSync(scratch, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }));

const createdBy = (package_, ...args) => spawnSync(process.execPath, [join(package_, "create.mjs"), ...args], { cwd: scratch, encoding: "utf8", input: "" });
const create = (...args) => createdBy(creator, ...args);
const json = (folder, name) => JSON.parse(readFileSync(join(scratch, folder, name), "utf8"));
const text = (folder, name) => readFileSync(join(scratch, folder, name), "utf8");

const template = (name) => readFileSync(join(ROOT, "npm/create-plugin/template", name), "utf8").replaceAll("\r\n", "\n");
test("the package carries the command and the template whole, the file npm would leave out among them", () => {
  const packed = spawnSync("npm pack --dry-run --json", { cwd: creator, encoding: "utf8", shell: true });
  const names = JSON.parse(packed.stdout)[0].files.map(({ path }) => path);
  const tracked = spawnSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], { cwd: creator, encoding: "utf8" }).stdout.split(/\r?\n/).filter(Boolean);
  assert.deepEqual(names.sort(), tracked.sort());
  assert.ok(names.includes("template/.gitignore"));
  assert.deepEqual(touched(join(creator, "template", "sdk")), []);
  assert.equal(readFileSync(join(creator, "LICENSE"), "utf8").replaceAll("\r\n", "\n"), template("LICENSE").replace("Your name", "Mario Hidalgo García (rgdevment)"));
});

test("installed by npm, which renames its .gitignore, it still gives the plugin one", () => {
  const installed = join(scratch, "installed");
  cpSync(creator, installed, { recursive: true, filter: (at) => !["node_modules", "package"].includes(basename(at)) });
  renameSync(join(installed, "template", ".gitignore"), join(installed, "template", ".npmignore"));
  const said = createdBy(installed, "installed-plugin", "--author", "Ana");
  assert.equal(said.status, 0, said.stderr);
  assert.equal(text("installed-plugin", ".gitignore"), template(".gitignore"));
  assert.ok(!existsSync(join(scratch, "installed-plugin", ".npmignore")));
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
    [["good-one", "--from", "diary"], /Unknown option '--from'/],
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
