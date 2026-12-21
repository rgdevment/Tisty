import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { carrying, FEED_AT_MOST, fits, LIST_AT_MOST, newest, only, serialOf } from "./feed-plugin-keys.mjs";

const SAMPLES = JSON.parse(
  readFileSync(new URL("../crates/tisty-plugin/src/samples_test.json", import.meta.url), "utf8"),
);
const [first, rotated] = [SAMPLES.signed.list, SAMPLES.signed.rotated];
const MANIFEST = {
  schema: 1,
  latest: "1.61.0",
  latestPrerelease: "1.62.0-rc.1",
  published: "2026-12-21T12:00:00Z",
  feeds: ["https://www.tisty.app/update/", "https://rgment.dev/update/tisty/", "https://raw.githubusercontent.com/rgdevment/Tisty/manifest/"],
};
const SCRIPT = new URL("./feed-plugin-keys.mjs", import.meta.url).pathname.replace(/^\/(?=[A-Z]:)/, "");

test("a real list is told by its serial, and none counts as zero", () => {
  assert.equal(serialOf(first), 1);
  assert.equal(serialOf(rotated), 2);
  assert.equal(serialOf(null), 0);
});
test("the newest is kept wherever it comes from, and a tie keeps the one already there", () => {
  assert.equal(newest([first, rotated]), rotated);
  assert.equal(newest([rotated, first]), rotated);
  assert.equal(newest([first, SAMPLES.signed["another-first"]]), first);
  assert.equal(newest([null, null]), null);
});
test("a list goes in whole beside what a release says, and one of before is replaced", () => {
  const said = JSON.parse(carrying({ ...MANIFEST, pluginKeys: first }, rotated));
  assert.deepEqual(said, { ...MANIFEST, pluginKeys: rotated });
  assert.equal("pluginKeys" in JSON.parse(carrying(MANIFEST, null)), false);
});
test("a real list fits, one past its cap is refused and so is a manifest past its own", () => {
  assert.ok(Buffer.byteLength(carrying(MANIFEST, rotated)) < FEED_AT_MOST - 1024);
  const padded = (weight) => ({ ...rotated, signature: rotated.signature + "x".repeat(weight - JSON.stringify(rotated).length) });
  assert.equal(serialOf(padded(LIST_AT_MOST)), 2);
  assert.throws(() => serialOf(padded(LIST_AT_MOST + 1)), /it may weigh 12288/);
  assert.throws(() => carrying({ ...MANIFEST, more: "x".repeat(3000) }, rotated), /it may weigh 13312/);
});
test("before a release the list is weighed inside the manifest it goes in, with room for the next version", () => {
  const more = (weight) => ({ ...MANIFEST, more: "x".repeat(weight) });
  const left = FEED_AT_MOST - Buffer.byteLength(carrying(more(0), rotated));
  assert.equal(fits(MANIFEST, rotated), 2);
  assert.equal(fits(MANIFEST, null), 0);
  assert.equal(fits(more(left - 256), rotated), 2);
  assert.throws(() => fits(more(left - 255), rotated), /it may weigh 13312/);
});
test("the caps leave 3 KB under what the app reads, and the app holds a list to the same one", () => {
  const constant = (path, name) => {
    const [, size, unit] = readFileSync(new URL(`../crates/${path}`, import.meta.url), "utf8").match(
      new RegExp(`${name}: usize = (\\d+) (\\* 1024|<< 10);`),
    );
    assert.ok(unit);
    return size * 1024;
  };
  assert.equal(constant("tisty-carrier/src/cloud/policy.rs", "READ_AT_MOST") - FEED_AT_MOST, 3 * 1024);
  assert.equal(constant("tisty-plugin/src/keys.rs", "LIST_AT_MOST"), LIST_AT_MOST);
});
test("what is not a list is refused", () => {
  for (const one of [{}, "x", 3, { body: "{}", signature: "" }, { body: '{"said":{"serial":0}}', signature: "" }, { body: "{}", ed: "", pq: "" }])
    assert.throws(() => serialOf(one));
});
test("run on a file it writes it, and a failure leaves the file as it was", () => {
  const room = mkdtempSync(join(tmpdir(), "feed-"));
  try {
    const [at, list] = [join(room, "release-manifest.json"), join(room, "list.json")];
    writeFileSync(at, JSON.stringify(MANIFEST));
    writeFileSync(list, JSON.stringify(first));
    const run = (...first) => spawnSync(process.execPath, [SCRIPT, ...first, at, list], { encoding: "utf8" });
    assert.equal(run("--fits").status, 0);
    assert.deepEqual(JSON.parse(readFileSync(at, "utf8")), MANIFEST);
    assert.equal(run().status, 0);
    const kept = readFileSync(at, "utf8");
    writeFileSync(list, "{}");
    assert.equal(run().status, 1);
    assert.equal(run("--fits").status, 1);
    assert.equal(readFileSync(at, "utf8"), kept);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
});
test("only the list changes, and only for a newer one", () => {
  const written = (manifest) => `${JSON.stringify(manifest, null, 2)}\n`;
  const bare = written(MANIFEST);
  for (const before of [bare, only(bare, first)]) {
    const after = only(before, rotated);
    const { pluginKeys, ...rest } = JSON.parse(after);
    assert.deepEqual(pluginKeys, rotated);
    assert.equal(written(rest), bare);
    assert.ok(after.startsWith(bare.slice(0, bare.lastIndexOf("\n}"))));
  }
  for (const list of [rotated, first, null]) assert.throws(() => only(only(bare, rotated), list), /carries the list 2/);
  assert.throws(() => only(JSON.stringify(MANIFEST), first), /not written as a release writes it/);
  assert.throws(() => only(bare, { ...rotated, signature: "x".repeat(LIST_AT_MOST) }), /it may weigh/);
});
test("what jq writes is what the manifest is read back as", { skip: spawnSync("jq", ["--version"]).status !== 0 }, () => {
  const { stdout } = spawnSync("jq", ["."], { input: JSON.stringify(MANIFEST), encoding: "utf8" });
  assert.deepEqual(JSON.parse(only(stdout.replaceAll("\r\n", "\n"), first)).pluginKeys, first);
});
test("run to look for a late one, it fails only while the feed is behind", () => {
  const room = mkdtempSync(join(tmpdir(), "feed-"));
  try {
    const [at, list] = [join(room, "release-manifest.json"), join(room, "list.json")];
    writeFileSync(at, `${JSON.stringify(MANIFEST, null, 2)}\n`);
    writeFileSync(list, "null");
    const run = (mode) => spawnSync(process.execPath, [SCRIPT, mode, at, list]).status;
    assert.equal(run("--late"), 0);
    writeFileSync(list, JSON.stringify(rotated));
    assert.deepEqual(["--late", "--only", "--late", "--only"].map(run), [1, 0, 0, 1]);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
});
