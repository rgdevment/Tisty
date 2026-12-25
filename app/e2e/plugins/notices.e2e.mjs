// What the person is told while a plugin's last writes take long: as its document opens again, and as Tisty closes.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, gone, pressed, seen, shown } from "../session.mjs";
import { found, linesAsked, PAGE, quitting, shut } from "./page.mjs";
import { slowed } from "./slow.mjs";

const run = driving("plugin-notices");
const ASKS_WITHIN = 45_000;
const SLOW_DOCUMENT = "Lo último de este documento está tardando en guardarse.";
const UNSAVED = "Leaving words todavía tiene algo sin guardar";

const answered = async (name) => (await run.browser.$(`//button[normalize-space()="${name}"]`)).click();
const asks = (text) =>
  run.browser.waitUntil(async () => (await shown(run.browser)).includes(text), {
    timeout: ASKS_WITHIN,
    timeoutMsg: `the window never told "${text}"`,
  });

describe("a plugin whose writes take long", { concurrency: false }, () => {
  before(() => quitting(run));
  afterEach(run.shot);
  after(run.done);

  it("has its document wait for them, and asks the person before Tisty closes over them", async () => {
    await slowed(run.browser, 6000);
    await linesAsked(run.browser);
    await pressed(run.browser, "nav-tasks");
    await found(run.browser, PAGE);
    await seen(run.browser, "Guardando lo último…");

    await shut(run.browser);
    await asks(SLOW_DOCUMENT);
    await asks(UNSAVED);
    await answered("Cancelar");
    await gone(run.browser, UNSAVED);
    assert.ok((await shown(run.browser)).includes(SLOW_DOCUMENT), "staying lost the document it was waiting for");

    await answered("Volver");
    await gone(run.browser, SLOW_DOCUMENT);
  });
});
