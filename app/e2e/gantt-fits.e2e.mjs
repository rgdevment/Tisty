// T19-38: a Gantt was drawn as wide as the window, so its title and last bars fell past the page's column.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, SLOW, welcomed } from "./session.mjs";
import { inMarkdownView, newDocument } from "./battery/kit.mjs";

const run = driving("gantt-fits");
const PLAN = [
  "# Plan de mudanza",
  "",
  "```mermaid",
  "gantt",
  "  title Mudanza completa",
  "  dateFormat YYYY-MM-DD",
  "  section Preparar",
  "  Embalar :a1, 2026-12-14, 5d",
  "  Contratar flete :a2, after a1, 2d",
  "  section Mudar",
  "  Mudanza :crit, a3, after a2, 3d",
  "  Ordenar la casa :a4, after a3, 10d",
  "```",
].join("\n");

// Where Diagrams is on, the block rests as a picture of the same drawing, in a shadow root on the page.
const isDrawn = () =>
  Boolean(
    document.querySelector("figure.diagram.drawn svg .titleText") ??
      document.querySelector("figure.plugin-block.drawn .plugin-block-picture")?.shadowRoot?.querySelector("img[src]"),
  );

// The words of a picture are measured on its drawing, laid out unseen at the width the picture has.
const measured = () => {
  const native = document.querySelector("figure.diagram .diagram-sheet");
  const shown = document.querySelector("figure.plugin-block .plugin-block-picture")?.shadowRoot?.querySelector("img");
  let room = native;
  let spills = false;
  if (!native) {
    const width = shown.getBoundingClientRect().width;
    room = document.createElement("div");
    room.style.cssText = `position:absolute;left:0;top:0;visibility:hidden;width:${width}px`;
    room.append(new DOMParser().parseFromString(decodeURIComponent(shown.src.slice(shown.src.indexOf(",") + 1)), "image/svg+xml").documentElement);
    room.firstElementChild.setAttribute("width", "100%");
    room.firstElementChild.removeAttribute("height");
    room.firstElementChild.style.maxWidth = "none";
    document.body.append(room);
    const scroller = shown.parentElement;
    spills =
      scroller.scrollWidth > scroller.clientWidth + 1 ||
      shown.getBoundingClientRect().right > document.documentElement.clientWidth + 1;
  }
  const box = room.getBoundingClientRect();
  // A name that does not fit its bar is drawn beside it, as taskTextOutsideRight or taskTextOutsideLeft.
  const words = [...room.querySelectorAll('svg .titleText, svg text[class*="taskText"]')].map((one) => {
    const at = one.getBoundingClientRect();
    return { text: one.textContent.trim(), inside: at.left >= box.left - 1 && at.right <= box.right + 1 };
  });
  const scrolls = spills || (Boolean(native) && room.scrollWidth > room.clientWidth + 1);
  if (!native) room.remove();
  return { scrolls, words };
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
    await newDocument(run);
    await inMarkdownView(run, PLAN);
    const seen = await inSheet(run.browser, seenDrawn);
    assert.equal(seen.scrolls, false, "the Gantt is wider than the page and scrolls");
    assert.deepEqual(
      seen.words.map((one) => one.text).sort(),
      ["Contratar flete", "Embalar", "Mudanza", "Mudanza completa", "Ordenar la casa"],
    );
    for (const one of seen.words) assert.ok(one.inside, `"${one.text}" falls outside the page`);
  });
});
