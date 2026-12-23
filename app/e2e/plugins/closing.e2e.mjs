// Tisty closed with its own button while a plugin still has writes in line: all of them reach the disk.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, livePages } from "../session.mjs";
import { LINES, linesAsked, PAGE, quitting, shut } from "./page.mjs";
import { slowed } from "./slow.mjs";

const run = driving("plugin-closing");
// The 30 together outlast the 20 s a write once waited for its turn, and end before the 30 s at which closing asks.
const EACH = 800;

const onDisk = () => {
  const text = livePages(run.home).map((file) => readFileSync(file, "utf8")).find((one) => one.includes(PAGE)) ?? "";
  return LINES.filter((line) => text.includes(line)).length;
};

const running = () =>
  new Promise((done) => {
    let said = "";
    const list = spawn("tasklist", ["/fi", "imagename eq tisty-gui.exe", "/nh"]);
    list.stdout.on("data", (some) => {
      said += some;
    });
    list.on("close", () => done(said.includes("tisty-gui.exe")));
  });

describe("closing Tisty with a plugin's writes in line", { concurrency: false }, () => {
  before(() => quitting(run));
  afterEach(run.shot);
  after(run.done);

  it("writes every line before it goes", async () => {
    await slowed(run.browser, EACH);
    await linesAsked(run.browser);
    const from = Date.now();
    const atClose = onDisk();
    await shut(run.browser);
    while (Date.now() - from < 60_000 && (await running())) await new Promise((done) => setTimeout(done, 200));
    console.log(`# ${atClose} of ${LINES.length} lines on disk when it was closed; ${onDisk()} after ${Date.now() - from} ms`);
    assert.equal(await running(), false, "Tisty never closed");
    assert.ok(atClose < LINES.length, "nothing was left to wait for");
    assert.equal(onDisk(), LINES.length);
  });
});
