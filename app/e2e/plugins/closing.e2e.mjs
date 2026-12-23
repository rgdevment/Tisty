// Tisty closed with its own button while a plugin still has writes in line: all of them reach the disk.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "../agent.mjs";
import { driving, keyed, livePages, pressed, SLOW, seen, welcomed } from "../session.mjs";
import { installed } from "./installed.mjs";
import { slowed } from "./slow.mjs";

const run = driving("plugin-closing");
const PAGE = "Pagina del complemento";
const LINES = Array.from({ length: 30 }, (_, at) => `linea ${at + 1}.`);
const SHEET = 'iframe[aria-label="Leaving words"]:not([aria-hidden="true"] *)';
const EACH = Number(process.env.EACH ?? 900);

const onDisk = () => {
  const text = livePages(run.home).map((file) => readFileSync(file, "utf8")).find((one) => one.includes(PAGE)) ?? "";
  return LINES.filter((line) => text.includes(line)).length;
};
const running = () =>
  new Promise((done) => {
    let said = "";
    const list = spawn("tasklist", ["/fi", "imagename eq tisty-gui.exe", "/nh"]);
    list.stdout.on("data", (some) => (said += some));
    list.on("close", () => done(said.includes("tisty-gui.exe")));
  });

describe("closing Tisty with a plugin's writes in line", { concurrency: false }, () => {
  before(async () => {
    await run.open();
    await welcomed(run.browser);
    const agent = agentOn(envOf(run.home));
    await agent.started();
    await agent.call("doc_create", { body: `---\nkind: leaving-words/page\n---\n\n# ${PAGE}\n\nAl principio.\n` });
    agent.stop();
    await run.close();
    installed(run.home, "leaving");
    const toml = join(run.home, "config", "sandboxes", "e2e", "config.toml");
    writeFileSync(toml, `on_close = "quit"\n${readFileSync(toml, "utf8").replace(/^on_close.*\n/m, "")}`);
    await run.open();
    await seen(run.browser, "Tareas");
  });
  afterEach(run.shot);
  after(run.done);

  it("writes every line before it goes", async () => {
    await pressed(run.browser, "nav-tasks");
    await run.browser.keys(["Control", "k"]);
    await run.browser.pause(500);
    await run.browser.keys(["Control", "a"]);
    await keyed(run.browser, PAGE, 0);
    await seen(run.browser, "en el título");
    await (await run.browser.$$(`//*[text()="${PAGE}"]`)).at(-1).click();
    const frame = await run.browser.$(SHEET);
    await frame.waitForExist({ timeout: SLOW });
    await slowed(run.browser, EACH);
    await run.browser.switchFrame(frame);
    await run.browser.waitUntil(() => run.browser.execute(() => document.documentElement.dataset.ready === "yes"), { timeout: SLOW });
    await run.browser.execute(() => document.getElementById("add").click());
    await run.browser.switchFrame(null);
    const from = Date.now();
    const atClose = onDisk();
    await run.browser.execute(() => {
      const shut = [...document.querySelectorAll('button[aria-label="Cerrar"]')].find((one) => one.getClientRects().length > 0);
      setTimeout(() => shut.click(), 100);
    });
    while (Date.now() - from < 100_000 && (await running())) await new Promise((done) => setTimeout(done, 200));
    const gone = Date.now() - from;
    console.log(`# ${EACH} ms each: ${atClose} of ${LINES.length} on disk when it was closed; gone in ${gone} ms with ${onDisk()}`);
    assert.equal(await running(), false, "Tisty never closed");
    assert.equal(onDisk(), LINES.length);
  });
});
