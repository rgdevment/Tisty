// A plugin that is not Tisty's own asks in its manifest for all a view may have as it opens, and another view for nothing.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, gone, SLOW, seen, welcomed } from "../session.mjs";
import { installed } from "./installed.mjs";
import { slowed, told } from "./slow.mjs";

const run = driving("plugin-opening");
const OPENING = "Abriendo…";

const opened = async (title) => (await run.browser.$(`//button[.//span[text()="${title}"]]`)).click();
const headers = (title) =>
  run.browser.execute((one) => document.querySelectorAll(`section[aria-label="${one}"] header`).length, title);
const inPage = async (work) => {
  const frame = await run.browser.$('iframe[aria-label="opening-views"]');
  await frame.waitForExist({ timeout: SLOW });
  await run.browser.switchFrame(frame);
  try {
    return await work();
  } finally {
    await run.browser.switchFrame(null);
  }
};

describe("a view of any plugin as it opens", { concurrency: false }, () => {
  before(async () => {
    await run.open();
    await welcomed(run.browser);
    await run.close();
    installed(run.home, "opening");
    await run.open();
    await seen(run.browser, "Vista entera");
  });
  afterEach(run.shot);
  after(run.done);

  it("stands covered until its page asks for what Tisty asked ahead, and draws its own header", async () => {
    await slowed(run.browser, 0);
    await opened("Vista entera");
    await seen(run.browser, OPENING);
    assert.deepEqual((await told(run.browser)).sort(), ["docs.list", "links.getNetwork"]);

    await gone(run.browser, OPENING);
    await inPage(() => seen(run.browser, "Tiene 2 respuestas"));

    assert.equal(await headers("Vista entera"), 0, "Tisty drew a header over the page's own");
    await seen(run.browser, "Lo muestra Opening views");
    assert.deepEqual((await told(run.browser)).sort(), ["docs.list", "links.getNetwork"], "a read was made twice");
  });

  it("says it is opening while a view that asks for nothing is slow to read, under Tisty's header", async () => {
    await slowed(run.browser, 2500, "docs.list");
    await opened("Vista comun");
    await seen(run.browser, OPENING);
    await gone(run.browser, OPENING);
    await inPage(() => seen(run.browser, "Tiene 1 respuestas"));
    assert.equal(await headers("Vista comun"), 1);
  });
});
