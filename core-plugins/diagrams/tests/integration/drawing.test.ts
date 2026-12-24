import assert from "node:assert/strict";
import { join } from "node:path";
import { type TestContext, test } from "node:test";
import type { Drawing } from "tisty-api";
import { tisty } from "../../sdk/simulated.mjs";
import words from "../../src/words/studio/en.json" with { type: "json" };
import { eventually, LENT, lent, quiet, release, SEQUENCE, waiting } from "../diagrams.ts";

const BY_HAND = {
  flow: "flowchart LR\n  A[Start] --> B{OK?}\n  B -->|yes| C((End))\n  B -.-> D[(Base)]\n",
  mind: "mindmap\n  root((Idea))\n    One\n      Leaf\n    Two\n",
  er: "erDiagram\n  cliente {\n    int id PK\n    string nombre\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n",
  classes:
    "classDiagram\n  class Animal {\n    <<abstract>>\n    +String name\n  }\n  class Duck\n  Animal <|-- Duck : inherits\n",
};
const STARTS = {
  mindmap: words.diagramDiagramStartMindmap,
  erDiagram: words.diagramDiagramStartSchema,
  flowchart: `${words.diagramDiagramStartFlow}  A --> B\n`,
  classDiagram: words.diagramDiagramStartClasses,
};
const OTHERS = [
  words.diagramDiagramStartBars,
  words.diagramDiagramStartPie,
  words.diagramDiagramStartGantt,
  words.diagramDiagramStartOther,
];

async function drawer(t: TestContext, uses: Record<string, string> = LENT) {
  const mine = await tisty(t, { uses });
  const frame = await mine.open("picture.html");
  const draw = async (source: string, dark = false) => {
    const said = await mine.ask(frame, "block.draw", {
      source,
      dark,
      width: 600,
      language: "mermaid",
    });
    return said.ok ? (said.value as Drawing).svg : null;
  };
  return { mine, frame, draw };
}
const tried = async (frame: Parameters<typeof lent>[0]) =>
  (await lent(frame)).map(({ source }) => source);

test("the four kinds the window works on are drawn by hand, their starts too, and the rest by Mermaid", async (t) => {
  const page = await drawer(t);

  for (const [name, source] of Object.entries({ ...BY_HAND, ...STARTS }))
    assert.match((await page.draw(source)) ?? "", /data-margined/, name);
  assert.deepEqual(await tried(page.frame), []);

  for (const source of OTHERS) assert.ok(await page.draw(source), source);
  assert.deepEqual(await tried(page.frame), OTHERS);
});

test("Mermaid draws what its own drawing fails to", async (t) => {
  const page = await drawer(t);
  await page.frame.evaluate(() => {
    const real = window.getComputedStyle.bind(window);
    let times = 0;
    window.getComputedStyle = (...asked) => {
      times += 1;
      // The first is only to look for a drawing already made.
      if (times !== 2) return real(...asked);
      throw new Error(`cannot draw ${asked.length}`);
    };
  });

  const svg = await page.draw(BY_HAND.flow);

  assert.doesNotMatch(svg ?? "", /data-margined/);
  assert.deepEqual(await tried(page.frame), [BY_HAND.flow]);
});

test("each drawing names its markers apart from the one before", async (t) => {
  const page = await drawer(t);
  const marker = (svg: string | null) => /id="(diagram-\d+-[^"]+)"/.exec(svg ?? "")?.[1];

  const one = marker(await page.draw(BY_HAND.flow));
  const another = marker(await page.draw(BY_HAND.flow));

  assert.ok(one);
  assert.notEqual(one, another);
});

test("Mermaid is asked at the lent address with the look wanted, and sized in the page's words", async (t) => {
  const page = await drawer(t);

  const light = await page.draw(SEQUENCE, false);
  const dark = await page.draw(SEQUENCE, true);

  for (const svg of [light, dark]) assert.match(svg ?? "", /--diagram-wide:10em/);
  const calls = await lent(page.frame);
  assert.equal(calls.length, 2);
  assert.match(calls[0].name, /^diagram-\d+$/);
  assert.equal(calls[0].source, SEQUENCE);
  assert.partialDeepStrictEqual(calls[0].settings, {
    startOnLoad: false,
    securityLevel: "strict",
    suppressErrorRendering: true,
    maxTextSize: 32 * 1024,
    theme: "default",
    darkMode: false,
    htmlLabels: false,
  });
  assert.partialDeepStrictEqual(calls[1].settings, { theme: "dark", darkMode: true });
});

test("the drawing keeps the size its words were written at, not shrunk to a room", async (t) => {
  const page = await drawer(t);

  const svg = await page.draw(`${SEQUENCE}%%styled\n%%size 320 80\n`);

  assert.match(svg ?? "", /--diagram-wide:20em/);
  assert.doesNotMatch(svg ?? "", /max-width/);
});

test("empty words, too long or naming too many parts draw nothing, and Mermaid is never asked", async (t) => {
  const page = await drawer(t);
  const links = `sequenceDiagram\n${"  A->>B: hola\n".repeat(600)}`;

  for (const source of ["", " \n\t ", `${SEQUENCE}${"x".repeat(32 * 1024)}`, links])
    assert.equal(await page.draw(source), null);

  assert.deepEqual(await tried(page.frame), []);
});

test("words right at the caps are drawn, and none past them", async (t) => {
  const page = await drawer(t);
  const lines = (count: number) => `sequenceDiagram\n${"A->>B: x\n".repeat(count)}`;
  const head = "sequenceDiagram\n  A->>B: ";
  const long = (size: number) => head + "x".repeat(size - head.length);

  assert.notEqual(await page.draw(lines(499)), null);
  assert.equal(await page.draw(lines(500)), null);
  assert.notEqual(await page.draw(long(32 * 1024)), null);
  assert.equal(await page.draw(long(32 * 1024 + 1)), null);
  assert.equal((await lent(page.frame)).length, 2);
});

test("words Mermaid cannot read draw nothing, and are tried again when asked again", async (t) => {
  const page = await drawer(t);
  const source = "sequenceDiagram\n  hiccup\n";

  assert.equal(await page.draw(source), null);
  assert.notEqual(await page.draw(source), null);
});

test("a lent address that does not answer draws nothing", async (t) => {
  const page = await drawer(t, { "mermaid@12": join(import.meta.dirname, "no-such-library.js") });

  assert.equal(await page.draw(SEQUENCE), null);
});

test("the lent Mermaid is asked for again after it did not answer once", async (t) => {
  const page = await drawer(t);
  let asked = 0;
  await page.frame.page().route("**/library.js", (route) => {
    asked += 1;
    return asked === 1 ? route.abort() : route.continue();
  });

  assert.equal(await page.draw(SEQUENCE), null);
  assert.notEqual(await page.draw(SEQUENCE), null, `the library was asked ${asked} times`);
});

test("one drawing is made at a time, since Mermaid keeps a single configuration", async (t) => {
  const page = await drawer(t);

  const first = page.draw("sequenceDiagram\n  slowly one\n");
  const second = page.draw("sequenceDiagram\n  slowly two\n", true);
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  await quiet();
  assert.equal((await lent(page.frame)).length, 1);

  await release(page.frame, 0);
  await first;
  await eventually(async () => (await waiting(page.frame)) === 2, "the second never began");
  await release(page.frame, 1);
  await second;

  const log = await page.frame.evaluate(() => Reflect.get(globalThis, "lent").log as string[]);
  assert.deepEqual(
    log.map((one) => one.split(" ")[0]),
    ["start", "end", "start", "end"],
  );
});

test("a drawing that failed does not stop the ones behind it", async (t) => {
  const page = await drawer(t);

  const [one, another] = await Promise.all([
    page.draw("sequenceDiagram\n  unreadable\n"),
    page.draw(SEQUENCE),
  ]);

  assert.equal(one, null);
  assert.notEqual(another, null);
});

const numbered = (at: number) => `sequenceDiagram\n  A->>B: number ${at}\n`;

test("a drawing already made in a look is given again without asking Mermaid", async (t) => {
  const page = await drawer(t);

  const first = await page.draw(SEQUENCE);
  const again = await page.draw(SEQUENCE);
  await page.draw(SEQUENCE, true);
  await page.draw(SEQUENCE, true);

  assert.equal(again, first);
  assert.equal((await lent(page.frame)).length, 2);
});

test("two asks for the same drawing at once make it once", async (t) => {
  const page = await drawer(t);

  const [one, another] = await Promise.all([page.draw(SEQUENCE), page.draw(SEQUENCE)]);

  assert.ok(one);
  assert.equal(another, one);
  assert.equal((await lent(page.frame)).length, 1);
});

test("the last 64 drawings are kept, and the one unused for longest is let go", async (t) => {
  const page = await drawer(t);
  const drawnByNow = async () => (await lent(page.frame)).length;
  for (let at = 0; at < 64; at += 1) await page.draw(numbered(at));

  await page.draw(numbered(0));
  assert.equal(await drawnByNow(), 64);
  await page.draw(numbered(64));
  await page.draw(numbered(0));
  assert.equal(await drawnByNow(), 65);
  await page.draw(numbered(1));

  assert.equal(await drawnByNow(), 66);
});

test("words that say the name of their own drawing are not kept, so renaming never changes them", async (t) => {
  const page = await drawer(t);
  const source = "sequenceDiagram\n  A->>B: diagram-1\n";

  await page.draw(source);
  await page.draw(source);

  assert.equal((await lent(page.frame)).length, 2);
});

test("a drawing made in another font is made again", async (t) => {
  const page = await drawer(t);
  await page.draw(SEQUENCE);
  await page.frame.evaluate(() => {
    document.body.style.fontFamily = "monospace";
  });

  await page.draw(SEQUENCE);

  assert.equal((await lent(page.frame)).length, 2);
});
