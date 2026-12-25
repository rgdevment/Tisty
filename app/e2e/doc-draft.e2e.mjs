// A word typed a moment before the app is killed is kept on the disk at the key, not when the save is due.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { drafted, draftsSaid, driving, keyed, newPage, pressed, savedMarkdown, seen, welcomed, written } from "./session.mjs";

const run = driving("doc-draft");
const TITLE = "Documento que no pierde palabras";
const FIRST = "Primer parrafo ya guardado";
const LAST = "Palabra tecleada justo antes del fin";

let left = "";

const storage = () => run.browser.execute(() => ({ ...localStorage }));

const reopen = async () => {
  await pressed(run.browser, "nav-tasks");
  await run.browser.keys(["Control", "k"]);
  await run.browser.pause(500);
  await keyed(run.browser, TITLE, 0);
  await seen(run.browser, "en el título");
  await (await run.browser.$$(`//*[text()="${TITLE}"]`)).at(-1).click();
};

describe("a document stopped right after a key", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("saves a document with a title and a first paragraph", async () => {
    await welcomed(run.browser);
    await newPage(run.browser, run.home);
    await keyed(run.browser, TITLE);
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, FIRST);
    await written(run.browser, FIRST);
    await savedMarkdown(run.home, FIRST);
  });

  it("stops the app once the word is in the draft on the disk, with no pause for the save", async () => {
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, LAST, 0);
    await written(run.browser, LAST);
    await drafted(run.home, LAST);
    await run.app.stop();
    left = draftsSaid(run.home);
  });

  it("brings the word back on the page and then into the saved file", async () => {
    await run.open();
    assert.ok(!JSON.stringify(await storage()).includes(LAST), "the new session still had the window's storage");
    await reopen();
    await written(run.browser, LAST).catch((why) => {
      throw new Error(`${why.message}; the app died with ${left}, and the disk now has ${draftsSaid(run.home)}`);
    });
    const saved = await savedMarkdown(run.home, LAST, { timeout: 60_000 });
    assert.ok(saved.text.includes(FIRST), `what was saved first is gone:\n${saved.text}`);
    assert.ok(saved.text.includes(LAST), `the word typed before the stop is not in the file:\n${saved.text}`);
  });
});
