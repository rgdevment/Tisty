import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { addressOf } from "../plugins/blockPicture";
import { FOUND, forgetDrawnWords, HERE, marksOn, type Spot } from "../plugins/drawnWords";

type Rect = { x: number; y: number; width: number; height: number };
type Measure = (text: string, from: number, to: number) => Rect;

const plain: Measure = (_, from, to) => ({
  x: 20 + from * 10,
  y: 40,
  width: (to - from) * 10,
  height: 10,
});
let measure: Measure;
let matrix: { a: number; d: number; e: number; f: number };

const room = () => document.querySelector("iframe");

beforeEach(() => {
  measure = plain;
  matrix = { a: 1, d: 1, e: 0, f: 0 };
  const append = document.body.append.bind(document.body);
  vi.spyOn(document.body, "append").mockImplementation((...nodes) => {
    append(...nodes);
    const view = (nodes[0] as HTMLIFrameElement).contentWindow as unknown as typeof globalThis;
    Object.assign(view.Element.prototype, {
      getScreenCTM: () => ({
        a: 1 / matrix.a,
        b: 0,
        c: 0,
        d: 1 / matrix.d,
        inverse: () => {
          if (!Number.isFinite(matrix.a * matrix.d)) throw new Error("not invertible");
          return matrix;
        },
      }),
    });
    Object.assign(view.Range.prototype, {
      getBoundingClientRect(this: Range) {
        const { x, y, width, height } = measure(
          (this.startContainer as Text).data,
          this.startOffset,
          this.endOffset,
        );
        return { x, y, width, height, left: x, top: y, right: x + width, bottom: y + height };
      },
    });
  });
});
afterEach(() => {
  forgetDrawnWords();
  vi.restoreAllMocks();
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
const read = (svg: string) => new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
const inks = (svg: string) => Array.from(read(svg).querySelectorAll(":scope > path"));

describe("where a word lies in a drawing", () => {
  it("is told in shares of the drawing, read back from the screen", () => {
    matrix = { a: 0.5, d: 0.5, e: -10, f: -5 };
    const marks = marksOn(drawing("<text>hola mundo</text>"), [spot(5, 10)]);
    expect(marks?.viewBox).toBe("0 0 200 100");
    expect(marks?.here).toEqual({ x: 25 / 200, y: 15 / 100, width: 25 / 200, height: 5 / 100 });
  });

  it("covers both halves of a word cut between two pieces of text", () => {
    measure = (text, from, to) => ({
      x: (text === "ho" ? 20 : 40) + from * 10,
      y: 40,
      width: (to - from) * 10,
      height: 10,
    });
    const marks = marksOn(drawing("<text><tspan>ho</tspan><tspan>la</tspan></text>"), [spot(0, 4)]);
    expect(marks?.here).toEqual({ x: 0.1, y: 0.4, width: 0.2, height: 0.1 });
    expect(
      inks(marks?.svg ?? "")[0]
        .getAttribute("d")
        ?.match(/M/g),
    ).toHaveLength(2);
  });

  it("takes the height of the whole text when an engine puts a part of it elsewhere", () => {
    measure = (text, from, to) => ({
      ...plain(text, from, to),
      y: to - from === text.length ? 40 : 0,
    });
    const marks = marksOn(drawing("<text>hola mundo</text>"), [spot(5, 10)]);
    expect(marks?.here).toEqual({ x: 70 / 200, y: 0.4, width: 0.25, height: 0.1 });
  });

  it("takes the whole text when a part of it lies beyond its sides", () => {
    measure = (text, from, to) =>
      to - from === text.length ? plain(text, from, to) : { x: 500, y: 40, width: 30, height: 10 };
    const marks = marksOn(drawing("<text>hola mundo</text>"), [spot(5, 10)]);
    expect(marks?.here).toEqual({ x: 0.1, y: 0.4, width: 0.5, height: 0.1 });
  });

  it("is not told at all when one of the words has no measure", () => {
    measure = (text, from, to) => ({ ...plain(text, from, to), width: text === "no" ? 0 : 10 });
    const labels = "<text>si</text><text>no</text>";
    expect(marksOn(drawing(labels), [spot(0, 2), spot(0, 2, { label: 1 })])).toBeNull();
    expect(marksOn(drawing(labels), [spot(0, 2, { label: 7 })])).toBeNull();
  });

  it.each([
    ["across", { a: Number.POSITIVE_INFINITY, d: 1 }],
    ["down", { a: 1, d: Number.POSITIVE_INFINITY }],
  ])("is not told for a drawing squashed flat %s", (_, flat) => {
    matrix = { ...flat, e: 0, f: 0 };
    expect(marksOn(drawing("<text>hola</text>"), [spot(0, 4)])).toBeNull();
  });

  it("is not told for a drawing with no viewBox", () => {
    expect(marksOn(drawing("<text>hola</text>", ""), [spot(0, 4)])).toBeNull();
  });
});

describe("the marks drawn over", () => {
  const source = '<rect width="200" height="100" fill="#000"/><text>uva y uva</text>';

  it("lay yellow under every word and orange under the one the person is at", () => {
    const marks = marksOn(drawing(source), [spot(0, 3, { here: false }), spot(6, 9)]);
    const [found, here] = inks(marks?.svg ?? "");
    expect(found.getAttribute("style")).toContain(`rgb(${FOUND} / `);
    expect(found.getAttribute("d")?.match(/M/g)).toHaveLength(2);
    expect(here.getAttribute("style")).toContain(`rgb(${HERE} / `);
    expect(here.getAttribute("d")).toBe("M80 40h30v10h-30z");
  });

  it("have no orange while the person is at none of them", () => {
    const marks = marksOn(drawing(source), [spot(0, 3, { here: false })]);
    expect(marks?.here).toBeNull();
    expect(marks?.svg).not.toContain(`rgb(${HERE}`);
  });

  it("show nothing of the drawing but its words, and only where one was found", () => {
    const marks = marksOn(drawing(source), [spot(0, 3)]);
    const root = read(marks?.svg ?? "");
    expect(root.querySelectorAll(":scope > svg, :scope > rect, :scope > text")).toHaveLength(0);
    const copies = Array.from(root.querySelectorAll(":scope > g[data-ink]"));
    expect(copies.map((one) => one.getAttribute("data-ink"))).toEqual(["found", "here"]);
    for (const one of copies) expect(one.getAttribute("clip-path")).toMatch(/^url\(#/);
    const rules = root.querySelector(":scope > style")?.textContent;
    expect(rules).toContain("[data-ink] *{visibility:hidden!important}");
    expect(rules).toContain(
      "text,text *,foreignObject,foreignObject *){visibility:visible!important}",
    );
  });
});

describe("the room a drawing is measured in", () => {
  const inside = () => room()?.contentDocument?.body;

  it("holds nothing that cleaning a drawing takes away", () => {
    const unsafe =
      '<image href="https://out.example/a.png"/><rect onload="x()"/><blink/><text>hola</text>';
    expect(marksOn(drawing(unsafe), [spot(0, 4)])).not.toBeNull();
    expect(inside()?.querySelector("text")).not.toBeNull();
    expect(inside()?.innerHTML).not.toMatch(/out\.example|onload|blink/);
  });

  it("takes in no drawing that carries a page of its own", () => {
    const foreign = "<foreignObject><div>hola</div></foreignObject><text>hola</text>";
    expect(marksOn(drawing(foreign), [spot(0, 4)])).toBeNull();
    expect(inside()?.innerHTML ?? "").toBe("");
  });

  it("is a sealed frame with no script, gone once the words are forgotten", () => {
    marksOn(drawing("<text>hola</text>"), [spot(0, 4)]);
    expect(room()?.getAttribute("sandbox")).toBe("allow-same-origin");
    expect(room()?.getAttribute("aria-hidden")).toBe("true");
    expect(room()?.inert).toBe(true);
    forgetDrawnWords();
    expect(room()).toBeNull();
  });
});
