import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { pixelsOf } = vi.hoisted(() => ({
  pixelsOf: vi.fn<(svg: string, width: number, height: number) => Promise<Uint8ClampedArray>>(),
}));
vi.mock("../plugins/painting", async (whole) => ({
  ...(await whole<typeof import("../plugins/painting")>()),
  pixelsOf,
}));

import { addressOf } from "../plugins/blockPicture";
import { FOUND, forgetDrawnWords, HERE, marksOn, type Spot } from "../plugins/drawnWords";
import { AT_ONCE, colourOf } from "../plugins/wordPlaces";

type Rect = { x: number; y: number; width: number; height: number };
type Pen = (rect: Rect, colour: readonly number[]) => void;

const read = (svg: string) => new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
const colouredIn = (root: Element) =>
  Array.from(root.querySelectorAll<SVGElement>("tspan")).flatMap((one) => {
    const [, said] = /fill:\s*rgb\(([^)]*)\)/.exec(one.getAttribute("style") ?? "") ?? [];
    return said ? [{ word: one, colour: said.split(/[\s,]+/).map(Number) }] : [];
  });

// Each letter is ten long and ten tall, and each text starts at its own x and y.
const placeOf = (word: Element): Rect => {
  const label = word.closest("text") as Element;
  const before = word.ownerDocument.createRange();
  before.setStart(label, 0);
  before.setEndBefore(word);
  const at = (side: string, otherwise: number) => Number(label.getAttribute(side) ?? otherwise);
  return {
    x: at("x", 20) + before.toString().length * 10,
    y: at("y", 40),
    width: (word.textContent ?? "").length * 10,
    height: 10,
  };
};

const painting =
  (also: (pen: Pen) => void = () => {}) =>
  async (svg: string, width: number, height: number) => {
    const root = read(svg);
    const box = (root.getAttribute("viewBox") ?? "").split(" ").map(Number);
    const pixels = new Uint8ClampedArray(width * height * 4);
    const pen: Pen = (rect, colour) => {
      const across = (x: number) => Math.round(((x - box[0]) / box[2]) * width);
      const down = (y: number) => Math.round(((y - box[1]) / box[3]) * height);
      for (let y = down(rect.y); y < down(rect.y + rect.height); y += 1)
        for (let x = across(rect.x); x < Math.min(width, across(rect.x + rect.width)); x += 1)
          pixels.set([...colour, 255], (y * width + x) * 4);
    };
    for (const { word, colour } of colouredIn(root)) pen(placeOf(word), colour);
    also(pen);
    return pixels;
  };

beforeEach(() => {
  pixelsOf.mockReset().mockImplementation(painting());
});
afterEach(() => {
  forgetDrawnWords();
});

const drawing = (inside: string, box = ' viewBox="0 0 200 100"') =>
  addressOf(
    `<svg xmlns="http://www.w3.org/2000/svg"${box} width="200" height="100">${inside}</svg>`,
  );
const spot = (from: number, to: number, more: Partial<Spot> = {}): Spot => ({
  label: 0,
  from,
  to,
  here: true,
  ...more,
});
const inks = (svg: string) => Array.from(read(svg).querySelectorAll(":scope > path"));
const boxOf = (one: Element | undefined) =>
  Array.from((one?.getAttribute("d") ?? "").matchAll(/M(\S+) (\S+?)h([\d.]+)v([\d.]+)/g), (m) =>
    m.slice(1).map((side) => Math.round(Number(side))),
  );

describe("where a word lies in a drawing", () => {
  it("is told in shares of the drawing", async () => {
    const marks = await marksOn(drawing("<text>hola mundo</text>"), [spot(5, 10)]);
    expect(marks?.viewBox).toBe("0 0 200 100");
    expect(marks?.here?.x).toBeCloseTo(0.35, 2);
    expect(marks?.here?.y).toBeCloseTo(0.4, 2);
    expect(marks?.here?.width).toBeCloseTo(0.25, 2);
    expect(marks?.here?.height).toBeCloseTo(0.1, 2);
  });

  it("covers both halves of a word cut between two pieces of text", async () => {
    const cut = drawing("<text><tspan>ho</tspan><tspan>la</tspan></text>");
    const marks = await marksOn(cut, [spot(0, 4)]);
    expect(boxOf(inks(marks?.svg ?? "")[0])).toEqual([
      [20, 40, 20, 10],
      [40, 40, 20, 10],
    ]);
    expect(marks?.here?.width).toBeCloseTo(0.2, 2);
  });

  it("takes in no pixel whose colour lies between those of two words", async () => {
    const [one, two] = [7, 8].map(colourOf);
    const between = one.map((level, at) => (level + two[at]) / 2);
    pixelsOf.mockImplementation(
      painting((pen) => pen({ x: 150, y: 90, width: 4, height: 4 }, between)),
    );
    const spots = Array.from({ length: 12 }, (_, at) => spot(at, at + 1, { here: false }));
    const marks = await marksOn(drawing("<text>aaaaaaaaaaaa</text>"), spots);
    expect(boxOf(inks(marks?.svg ?? "")[0])).toEqual(
      spots.map(({ from }) => [20 + from * 10, 40, 10, 10]),
    );
  });

  it("is told for more words than there are colours, each in its place", async () => {
    const many = AT_ONCE + 3;
    const labels = Array.from(
      { length: many },
      (_, at) => `<text x="${(at % 19) * 10}" y="${Math.floor(at / 19) * 3}">a</text>`,
    );
    const spots = labels.map((_, label) => spot(0, 1, { label, here: label === many - 1 }));
    const marks = await marksOn(drawing(labels.join("")), spots);
    expect(pixelsOf).toHaveBeenCalledTimes(2);
    const last = many - 1;
    expect(marks?.here?.x).toBeCloseTo(((last % 19) * 10) / 200, 2);
    expect(marks?.here?.y).toBeCloseTo((Math.floor(last / 19) * 3) / 100, 2);
  });

  it("is not told at all when one of the words is nowhere to be seen", async () => {
    const labels = '<text>si</text><text x="900">no</text>';
    expect(await marksOn(drawing(labels), [spot(0, 2), spot(0, 2, { label: 1 })])).toBeNull();
    expect(await marksOn(drawing(labels), [spot(0, 2, { label: 7 })])).toBeNull();
  });

  it.each([
    ["none", ""],
    ["one squashed flat", ' viewBox="0 0 0 100"'],
    ["one that is no numbers", ' viewBox="a b c d"'],
  ])("is not told for a drawing with %s viewBox", async (_, box) => {
    expect(await marksOn(drawing("<text>hola</text>", box), [spot(0, 4)])).toBeNull();
    expect(pixelsOf).not.toHaveBeenCalled();
  });

  it("is not told when the drawing cannot be painted, and the next one still is", async () => {
    pixelsOf.mockRejectedValueOnce(new DOMException("tainted", "SecurityError"));
    expect(await marksOn(drawing("<text>hola</text>"), [spot(0, 4)])).toBeNull();
    expect(await marksOn(drawing("<text>otra</text>"), [spot(0, 4)])).not.toBeNull();
  });

  it("is looked for once while only the word the person is at changes", async () => {
    const address = drawing("<text>uva y uva</text>");
    await marksOn(address, [spot(0, 3), spot(6, 9, { here: false })]);
    const marks = await marksOn(address, [spot(0, 3, { here: false }), spot(6, 9)]);
    expect(marks?.here?.x).toBeCloseTo(0.4, 2);
    expect(pixelsOf).toHaveBeenCalledTimes(1);
  });

  it("is not looked for once nobody wants it any more", async () => {
    const address = drawing("<text>hola</text>");
    let wanted = true;
    const first = marksOn(address, [spot(0, 4)]);
    const second = marksOn(address, [spot(0, 2)], () => wanted);
    wanted = false;
    expect(await first).not.toBeNull();
    expect(await second).toBeNull();
    expect(pixelsOf).toHaveBeenCalledTimes(1);
  });
});

describe("the marks drawn over", () => {
  const source = '<rect width="200" height="100" fill="#000"/><text>uva y uva</text>';

  it("lay yellow under every word and orange under the one the person is at", async () => {
    const marks = await marksOn(drawing(source), [spot(0, 3, { here: false }), spot(6, 9)]);
    const [found, here] = inks(marks?.svg ?? "");
    expect(found.getAttribute("style")).toContain(`rgb(${FOUND} / `);
    expect(found.getAttribute("d")?.match(/M/g)).toHaveLength(2);
    expect(here.getAttribute("style")).toContain(`rgb(${HERE} / `);
    expect(boxOf(here)).toEqual([[80, 40, 30, 10]]);
  });

  it("have no orange while the person is at none of them", async () => {
    const marks = await marksOn(drawing(source), [spot(0, 3, { here: false })]);
    expect(marks?.here).toBeNull();
    expect(marks?.svg).not.toContain(`rgb(${HERE}`);
  });

  it("show nothing of the drawing but its words, and only where one was found", async () => {
    const marks = await marksOn(drawing(source), [spot(0, 3)]);
    const root = read(marks?.svg ?? "");
    expect(root.querySelectorAll(":scope > svg, :scope > rect, :scope > text")).toHaveLength(0);
    const copies = Array.from(root.querySelectorAll(":scope > g[data-ink]"));
    expect(copies.map((one) => one.getAttribute("data-ink"))).toEqual(["found", "here"]);
    for (const one of copies) expect(one.getAttribute("clip-path")).toMatch(/^url\(#/);
    const rules = root.querySelector(":scope > style")?.textContent;
    expect(rules).toContain("[data-ink] *{visibility:hidden!important;clip-path:none!important}");
    expect(rules).toContain(
      "text,text *,foreignObject,foreignObject *){visibility:visible!important}",
    );
  });
});

describe("the drawing painted to find its words", () => {
  const paintedNow = () => pixelsOf.mock.calls[0]?.[0] ?? "";

  it("holds nothing that cleaning a drawing takes away", async () => {
    const unsafe =
      '<image href="https://out.example/a.png"/><rect onload="x()"/><blink/><text>hola</text>';
    expect(await marksOn(drawing(unsafe), [spot(0, 4)])).not.toBeNull();
    expect(paintedNow()).toContain("hola");
    expect(paintedNow()).not.toMatch(/out\.example|onload|blink/);
  });

  it("is never one that carries a page of its own", async () => {
    const foreign = "<foreignObject><div>hola</div></foreignObject><text>hola</text>";
    expect(await marksOn(drawing(foreign), [spot(0, 4)])).toBeNull();
    expect(pixelsOf).not.toHaveBeenCalled();
  });

  it("shows nothing but the words looked for, whatever its own rules say", async () => {
    await marksOn(drawing('<g opacity="0.2"><rect/><text>hola</text></g>'), [spot(0, 2)]);
    const root = read(paintedNow());
    const [{ word }] = colouredIn(root);
    expect(word.style.getPropertyValue("visibility")).toBe("visible");
    expect(word.textContent).toBe("ho");
    for (const one of root.querySelectorAll<SVGElement>("g, rect, text")) {
      expect(one.style.getPropertyValue("visibility")).toBe("hidden");
      expect(one.style.getPropertyPriority("visibility")).toBe("important");
      expect(one.style.getPropertyValue("clip-path")).toBe("none");
    }
  });

  it("never enters the page", async () => {
    const before = document.documentElement.outerHTML;
    await marksOn(drawing("<text>hola</text>"), [spot(0, 4)]);
    expect(document.documentElement.outerHTML).toBe(before);
  });
});
