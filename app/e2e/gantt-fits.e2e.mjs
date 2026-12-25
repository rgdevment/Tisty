// T19-38: a Gantt was drawn as wide as the window, so its title and last bars fell past the page's column.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { found } from "./plugins/page.mjs";
import { driving, inSheet, SLOW, welcomed, written } from "./session.mjs";

const run = driving("gantt-fits");
// Tisty draws only the diagrams of its guide: on any other page a plugin does.
const GUIDE_PAGE = "Uno de cada cosa";
const NAMES = ["Control", "El otoño de Rina y Roger", "Paseos largos", "Refuerzo"];

// The page is long, so its Gantt is brought into sight before it is waited for.
const isDrawn = () => {
  const figures = [...document.querySelectorAll("figure.diagram")];
  if (figures.some((one) => one.matches(".drawn") && one.querySelector("svg .titleText"))) return true;
  figures.find((one) => /^\s*gantt\b/.test(one.querySelector("code")?.textContent ?? ""))?.scrollIntoView({ block: "center" });
  return false;
};

const measured = () => {
  const room = document.querySelector("figure.diagram.drawn svg .titleText").closest(".diagram-sheet");
  const box = room.getBoundingClientRect();
  // A name that does not fit its bar is drawn beside it, as taskTextOutsideRight or taskTextOutsideLeft.
  const words = [...room.querySelectorAll('svg .titleText, svg text[class*="taskText"]')].map((one) => {
    const at = one.getBoundingClientRect();
    return { text: one.textContent.trim(), inside: at.left >= box.left - 1 && at.right <= box.right + 1 };
  });
  return { scrolls: room.scrollWidth > room.clientWidth + 1, words };
};

const seenDrawn = async () => {
  await run.browser.waitUntil(() => run.browser.execute(isDrawn), {
    timeout: SLOW,
    timeoutMsg: "the Gantt was never drawn",
  });
  return run.browser.execute(measured);
};

describe("T19-38 a wide Gantt", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("fits the width, with its title and every bar's name", async () => {
    await run.browser.setWindowSize(1600, 900).catch(() => {});
    await welcomed(run.browser);
    await found(run.browser, GUIDE_PAGE);
    await written(run.browser, GUIDE_PAGE);
    const seen = await inSheet(run.browser, seenDrawn);
    assert.equal(seen.scrolls, false, "the Gantt is wider than the page and scrolls");
    assert.deepEqual(seen.words.map((one) => one.text).sort(), NAMES);
    for (const one of seen.words) assert.ok(one.inside, `"${one.text}" falls outside the page`);
  });
});
