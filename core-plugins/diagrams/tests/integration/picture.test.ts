import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import type { Drawing } from "tisty-api";
import { tisty } from "../../sdk/simulated.mjs";
import { LENT, lent, SEQUENCE } from "../diagrams.ts";

const NS = "http://www.w3.org/2000/svg";

async function picture(t: TestContext) {
  const mine = await tisty(t, { uses: LENT });
  const frame = await mine.open("picture.html");
  const ask = (source: string, dark = false, width = 600) =>
    mine.ask(frame, "block.draw", { source, dark, width, language: "mermaid" });
  const drawn = async (source: string, dark = false, width = 600) => {
    const said = await ask(source, dark, width);
    assert.equal(said.ok, true, `${said.refused?.message}`);
    const drawing = said.value as Drawing;
    const root = await frame.evaluate((svg) => {
      const one = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
      return {
        wide: one.getAttribute("width"),
        tall: one.getAttribute("height"),
        viewBox: one.getAttribute("viewBox"),
      };
    }, drawing.svg);
    return { drawing, ...root };
  };
  return { mine, frame, ask, drawn };
}

const FLOW = "flowchart LR\n  A[Start] --> B{OK?}\n";

test("the page that draws the picture answers for it, wearing Tisty's look", async (t) => {
  const page = await picture(t);

  assert.equal(await page.frame.evaluate(() => document.documentElement.dataset.theme), "light");
  assert.equal((await page.ask(SEQUENCE)).ok, true);
});

test("the drawing comes at the size its viewBox says, whatever the room or the page's words", async (t) => {
  const page = await picture(t);
  const source = `${SEQUENCE}%%size 160 50\n`;
  const first = await page.drawn(source);
  await page.frame.evaluate(() => (document.body.style.fontSize = "10px"));
  const second = await page.drawn(source, false, 150);

  for (const one of [first, second])
    assert.deepEqual([one.wide, one.tall, one.viewBox], ["160", "50", "0 0 160 50"]);
});

test("its width is said in the page's letters, and Mermaid's own are a pixel larger", async (t) => {
  const page = await picture(t);
  const source = `${SEQUENCE}%%size 480 90\n`;
  const wearing = (size: string) =>
    page.frame.evaluate(
      (said) => document.documentElement.style.setProperty("--tisty-size", said),
      size,
    );
  await wearing("15px");
  const { drawing } = await page.drawn(source);

  assert.ok(Math.abs((drawing.letters ?? 0) * 15 - 480) < 1e-5, `${drawing.letters}`);
  await wearing("16px");
  assert.equal((await page.drawn(source)).drawing.letters, 30);
  await wearing("");
  assert.equal((await page.drawn(source)).drawing.letters, drawing.letters);
  assert.equal(drawing.above, 32);
});

test("a drawing of the window's own brings its margin, and says its width in its own letters", async (t) => {
  const page = await picture(t);

  const { drawing, viewBox } = await page.drawn(FLOW);

  const wide = Number(viewBox?.split(" ")[2]);
  assert.ok(Math.abs((drawing.letters ?? 0) * 13 - wide) < 0.1, `${drawing.letters} ${wide}`);
  assert.equal("above" in drawing, false);
  assert.equal(drawing.whole, false);
});

for (const kind of ["gantt", "xychart", "radar", "sankey", "pie", "quadrantChart"])
  test(`a ${kind} asks to be seen whole in a narrower room`, async (t) => {
    const page = await picture(t);

    assert.equal((await page.drawn(`${kind}\n  x\n`)).drawing.whole, true);
  });

test("a sequence diagram does not ask to be seen whole", async (t) => {
  const page = await picture(t);

  assert.equal((await page.drawn(SEQUENCE)).drawing.whole, false);
  assert.equal((await page.drawn("flowchart-v2\n  x\n")).drawing.whole, false);
});

test("the dark look is drawn when it is asked for", async (t) => {
  const page = await picture(t);

  await page.drawn(SEQUENCE, true);

  assert.deepEqual(
    (await lent(page.frame)).map(({ settings }) => settings.theme),
    ["dark"],
  );
});

test("a drawing that has no size to read is sent back as it is", async (t) => {
  const page = await picture(t);

  for (const extra of ["%%unsized", "%%size 0 50"]) {
    const said = await page.ask(`${SEQUENCE}${extra}\n`);
    const { svg, letters } = said.value as Drawing;
    assert.equal(letters, undefined);
    assert.ok(!svg.includes(" width="), svg);
    assert.ok(svg.startsWith(`<svg xmlns="${NS}"`), svg);
  }
});

test("words that draw nothing are refused, so the block leaves as its code", async (t) => {
  const page = await picture(t);

  for (const source of ["", "sequenceDiagram\n  unreadable\n"]) {
    const said = await page.ask(source);
    assert.equal(said.ok, false, source);
    assert.equal(said.refused?.message, "failed");
  }
});
