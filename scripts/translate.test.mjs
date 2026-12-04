import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { checkOnce, prepare, watch } from "./translate.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "translate.mjs");
const temps = [];
after(() => temps.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

const tempRoot = () => {
  const dir = mkdtempSync(join(tmpdir(), "translate-test-"));
  temps.push(dir);
  return dir;
};

const write = (root, rel, content) => {
  const path = join(root, rel);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
};

const smallRoot = ({ es = false } = {}) => {
  const root = tempRoot();
  write(root, "locales/en/meta.json", '{\n  "name": "English"\n}\n');
  write(root, "locales/en/app/a.json", '{\n  "hello": "Hello {{name}}",\n  "bye": "Bye"\n}\n');
  write(root, "locales/en/app/b.json", '{\n  "x": "X"\n}\n');
  write(root, "locales/en/shell/s.json", '{\n  "y": "Y {{count}}"\n}\n');
  if (es) {
    write(root, "locales/es/meta.json", '{\n  "name": "Español"\n}\n');
    write(root, "locales/es/app/a.json", "{}\n");
    write(root, "locales/es/app/b.json", "{}\n");
    write(root, "locales/es/shell/s.json", "{}\n");
  }
  return root;
};

const listFiles = (dir) =>
  readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(dir, join(entry.parentPath ?? entry.path, entry.name)).replaceAll("\\", "/"))
    .sort();

test("prepare copies English into a new folder and blanks the name", () => {
  const root = smallRoot();
  const result = prepare(root, "fr");
  assert.equal(result.created, true);
  assert.equal(result.parent, null);
  const en = join(root, "locales", "en");
  const fr = join(root, "locales", "fr");
  assert.deepEqual(listFiles(fr), listFiles(en));
  for (const file of listFiles(en).filter((f) => f !== "meta.json")) {
    assert.equal(readFileSync(join(fr, file), "utf8"), readFileSync(join(en, file), "utf8"), file);
  }
  assert.deepEqual(JSON.parse(readFileSync(join(fr, "meta.json"), "utf8")), { name: "" });
});

test("prepare on the real locales gives the same file set as English", () => {
  const root = tempRoot();
  cpSync(join(here, "..", "locales"), join(root, "locales"), { recursive: true });
  const result = prepare(root, "fr");
  assert.equal(result.created, true);
  assert.deepEqual(listFiles(join(root, "locales", "fr")), listFiles(join(root, "locales", "en")));
});

test("a regional code writes empty files and names its parent", () => {
  const root = smallRoot({ es: true });
  const result = prepare(root, "es-CL");
  assert.equal(result.created, true);
  assert.equal(result.parent, "es");
  const dir = join(root, "locales", "es-CL");
  assert.deepEqual(listFiles(dir), listFiles(join(root, "locales", "en")));
  for (const file of listFiles(dir).filter((f) => f !== "meta.json")) {
    assert.equal(readFileSync(join(dir, file), "utf8").trim(), "{}", file);
  }
  assert.deepEqual(JSON.parse(readFileSync(join(dir, "meta.json"), "utf8")), { name: "" });
});

test("an existing folder is left untouched", () => {
  const root = smallRoot();
  write(root, "locales/fr/meta.json", '{"name": "Français"}');
  write(root, "locales/fr/app/a.json", '{"hello": "Salut {{name}}"}');
  write(root, "locales/fr/notes.txt", "mine");
  const result = prepare(root, "fr");
  assert.equal(result.created, false);
  assert.equal(readFileSync(join(root, "locales/fr/meta.json"), "utf8"), '{"name": "Français"}');
  assert.equal(readFileSync(join(root, "locales/fr/app/a.json"), "utf8"), '{"hello": "Salut {{name}}"}');
  assert.equal(readFileSync(join(root, "locales/fr/notes.txt"), "utf8"), "mine");
  assert.deepEqual(listFiles(join(root, "locales/fr")), ["app/a.json", "meta.json", "notes.txt"]);
});

test("checkOnce reports the missing name, then passes, then names file and line of a broken variable", () => {
  const root = smallRoot();
  prepare(root, "fr");
  const first = checkOnce(root, "fr");
  assert.ok(first.errors >= 1);
  assert.match(first.text, /meta\.json/);
  assert.match(first.text, /no "name"/);

  write(root, "locales/fr/meta.json", '{\n  "name": "Français"\n}\n');
  const second = checkOnce(root, "fr");
  assert.equal(second.errors, 0);

  const file = join(root, "locales/fr/app/a.json");
  writeFileSync(file, readFileSync(file, "utf8").replace("{{name}}", "{{nmae}}"));
  const third = checkOnce(root, "fr");
  assert.ok(third.errors >= 1);
  assert.match(third.text, /locales\/fr\/app\/a\.json line 2/);
});

test("watch reports a broken variable with file and line, and stop closes it", async () => {
  const root = smallRoot();
  prepare(root, "fr");
  write(root, "locales/fr/meta.json", '{\n  "name": "Français"\n}\n');
  let stop;
  try {
    const reported = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("watch did not report in 5 s")), 5000);
      stop = watch(
        root,
        "fr",
        (result) => {
          if (result.errors > 0 && /a\.json line 2/.test(result.text)) {
            clearTimeout(timer);
            resolve(result);
          }
        },
        { delay: 50 },
      );
      setTimeout(() => {
        const file = join(root, "locales/fr/app/a.json");
        writeFileSync(file, readFileSync(file, "utf8").replace("{{name}}", "{{nmae}}"));
      }, 100);
    });
    const result = await reported;
    assert.match(result.text, /locales\/fr\/app\/a\.json line 2/);
  } finally {
    stop?.();
  }
});

const cli = (...args) => spawnSync(process.execPath, [script, ...args], { encoding: "utf8", timeout: 30000 });

test("CLI without a code exits 2", () => {
  const root = smallRoot();
  const r = cli("--root", root, "--once");
  assert.equal(r.status, 2);
});

test("CLI with an invalid code exits 2 and creates nothing", () => {
  const root = smallRoot();
  for (const bad of ["FR", "../x"]) {
    const r = cli(bad, "--root", root, "--once");
    assert.equal(r.status, 2, bad);
  }
  assert.deepEqual(readdirSync(join(root, "locales")), ["en"]);
  assert.equal(existsSync(join(root, "x")), false);
});

test("CLI with --root and no value exits 2", () => {
  const r = cli("fr", "--root");
  assert.equal(r.status, 2);
  assert.match(r.stderr, /--root needs a value/);
});

test("CLI with a fresh valid code creates the folder and exits 1 until the name is set", () => {
  const root = smallRoot();
  const r = cli("fr", "--root", root, "--once");
  assert.equal(r.status, 1, r.stderr + r.stdout);
  assert.ok(existsSync(join(root, "locales", "fr", "meta.json")));
  assert.match(r.stdout, /Created locales\/fr\//);
});

test("CLI on an existing folder says it already exists", () => {
  const root = smallRoot();
  prepare(root, "fr");
  write(root, "locales/fr/meta.json", '{\n  "name": "Français"\n}\n');
  const r = cli("fr", "--root", root, "--once");
  assert.equal(r.status, 0, r.stderr + r.stdout);
  assert.match(r.stdout, /already exists/);
});

test("prepare throws when locales/en is missing and writes nothing", () => {
  const root = tempRoot();
  mkdirSync(join(root, "locales"));
  assert.throws(() => prepare(root, "fr"), /no en folder/);
  assert.deepEqual(readdirSync(join(root, "locales")), []);
});

test("CLI exits 2 with nothing created when locales/en is missing", () => {
  const root = tempRoot();
  mkdirSync(join(root, "locales"));
  const r = cli("fr", "--root", root, "--once");
  assert.equal(r.status, 2);
  assert.match(r.stderr, /Nothing was created/);
  assert.deepEqual(readdirSync(join(root, "locales")), []);
});

test("prepare throws when locales/<code> is a file, and the CLI exits 2", () => {
  const root = smallRoot();
  write(root, "locales/fr", "i am a file");
  assert.throws(() => prepare(root, "fr"), /is a file, not a folder/);
  const r = cli("fr", "--root", root, "--once");
  assert.equal(r.status, 2);
  assert.match(r.stderr, /Nothing was created/);
  assert.equal(readFileSync(join(root, "locales/fr"), "utf8"), "i am a file");
});

test("CLI with two codes exits 2 and creates nothing", () => {
  const root = smallRoot();
  const r = cli("fr", "de", "--root", root, "--once");
  assert.equal(r.status, 2);
  assert.match(r.stderr, /One language at a time/);
  assert.deepEqual(readdirSync(join(root, "locales")), ["en"]);
});
