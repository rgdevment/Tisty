import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../core", () => ({ copiedHtml: () => Promise.resolve() }));
vi.mock("../api/plugins", () => ({ pluginCall: vi.fn().mockResolvedValue({}) }));

type Run = (args: unknown) => Promise<unknown>;
const drawings: Run[] = [];

vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (into: HTMLElement, _: unknown, wiring: { methods: Record<string, { run: Run }> }) => {
        const frame = into.ownerDocument.createElement("iframe");
        into.append(frame);
        drawings.push(wiring.methods["block.setDrawing"].run);
        const stop = vi.fn();
        return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
      },
    ),
  };
});

import { t } from "../locales";
import { pluginBlocks } from "../plugins/blocks";
import { chosenWhole, copiedAs } from "../ui/copying";
import { usePageFinder } from "../ui/PageFinder";
import { hitsIn, pageSeeker } from "../ui/pageSeeking";

const charts: OpenPlugin = {
  id: "charts",
  name: "c",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "chart", title: "T", entry: "b.html" }],
  },
};

const FENCE = (source: string) =>
  `<figure class="code"><pre><code class="language-chart">${source}</code></pre></figure>`;

const SVG = (inside: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20">${inside}</svg>`;

const LABELS = (...labels: string[]) => SVG(labels.map((one) => `<text>${one}</text>`).join(""));

const pageOf = (html: string) => {
  document.body.innerHTML = `<article class="page">${html}</article>`;
  pluginBlocks(document, [charts]);
  return {
    sheet: document.querySelector(".page") as Element,
    blocks: Array.from(document.querySelectorAll<HTMLElement>("figure.plugin-block")),
  };
};

const marks = (blocks: readonly HTMLElement[]) =>
  blocks.map((one) => one.getAttribute("data-sought"));

beforeEach(() => {
  drawings.length = 0;
});
afterEach(() => {
  document.head.innerHTML = "";
  document.body.innerHTML = "";
  document.getSelection()?.removeAllRanges();
});

describe("words sought in a plugin's block", () => {
  it("are stepped through between the text before it and the text after it", async () => {
    const { sheet, blocks } = pageOf(`<p>uva antes</p>${FENCE("x")}<p>uva después</p>`);
    await drawings[0]({ svg: LABELS("uva") });
    const [before, block, after] = hitsIn(sheet, "uva");
    expect((before as Range).startContainer.textContent).toBe("uva antes");
    expect(block).toEqual({ drawn: blocks[0], label: 0, from: 0, to: 3 });
    expect((after as Range).startContainer.textContent).toBe("uva después");
  });

  it("are stepped through one by one when the block holds them twice", async () => {
    const { sheet, blocks } = pageOf(`${FENCE("x")}${FENCE("y")}<p>uva</p>`);
    await drawings[0]({ svg: LABELS("uva y uva") });
    await drawings[1]({ svg: LABELS("uva") });
    const seeker = pageSeeker(sheet);
    expect(seeker.seek("uva")).toEqual({ at: 1, of: 4 });
    expect(marks(blocks)).toEqual(["here", "found"]);
    expect(seeker.step(1)).toEqual({ at: 2, of: 4 });
    expect(marks(blocks)).toEqual(["here", "found"]);
    expect(seeker.step(1)).toEqual({ at: 3, of: 4 });
    expect(marks(blocks)).toEqual(["found", "here"]);
    expect(seeker.step(1)).toEqual({ at: 4, of: 4 });
    expect(marks(blocks)).toEqual(["found", "found"]);
  });

  it("are each a place of their own when two lie in one drawing", async () => {
    const { sheet, blocks } = pageOf(FENCE("x"));
    await drawings[0]({ svg: LABELS("uva y uva", "uva") });
    expect(hitsIn(sheet, "uva")).toEqual([
      { drawn: blocks[0], label: 0, from: 0, to: 3 },
      { drawn: blocks[0], label: 0, from: 6, to: 9 },
      { drawn: blocks[0], label: 1, from: 0, to: 3 },
    ]);
    const seeker = pageSeeker(sheet);
    expect(seeker.seek("uva")).toEqual({ at: 1, of: 3 });
    expect(seeker.step(1)).toEqual({ at: 2, of: 3 });
    expect(marks(blocks)).toEqual(["here"]);
  });

  it("are never found across two labels", async () => {
    const { sheet } = pageOf(FENCE("x"));
    await drawings[0]({ svg: LABELS("Hola", "mundo") });
    expect(hitsIn(sheet, "holamundo")).toHaveLength(0);
    expect(hitsIn(sheet, "hola mundo")).toHaveLength(0);
    expect(hitsIn(sheet, "mundo")).toHaveLength(1);
  });

  it("are found with no case and no accent", async () => {
    const { sheet } = pageOf(FENCE("x"));
    await drawings[0]({ svg: LABELS("La ACCIÓN") });
    expect(hitsIn(sheet, "accion")).toHaveLength(1);
  });

  it("are read out of a drawing once, however many letters are typed, and again when it changes", async () => {
    const { sheet } = pageOf(FENCE("x"));
    await drawings[0]({ svg: LABELS("Hola") });
    const reads = vi.spyOn(DOMParser.prototype, "parseFromString");
    for (const typed of ["h", "ho", "hol", "hola"]) expect(hitsIn(sheet, typed)).toHaveLength(1);
    expect(reads).toHaveBeenCalledOnce();
    await drawings[0]({ svg: LABELS("Adiós") });
    expect(hitsIn(sheet, "hola")).toHaveLength(0);
    expect(hitsIn(sheet, "adios")).toHaveLength(1);
    reads.mockRestore();
  });

  it("are found once in a label drawn twice, for a reader that takes it one way or the other", async () => {
    const { sheet } = pageOf(FENCE("x"));
    const twice =
      "<switch><foreignObject><div>Cocinar</div></foreignObject><text>Cocinar</text></switch>";
    await drawings[0]({ svg: SVG(`${twice}<text>Comer</text>`) });
    expect(hitsIn(sheet, "cocinar")).toHaveLength(1);
    expect(hitsIn(sheet, "comer")).toHaveLength(1);
  });

  it("are read from its fence when it has no drawing", () => {
    const { sheet, blocks } = pageOf(FENCE("Éxito, exito"));
    expect(hitsIn(sheet, "exito")).toEqual([
      { drawn: blocks[0], label: 0, from: 0, to: 5 },
      { drawn: blocks[0], label: 0, from: 7, to: 12 },
    ]);
  });

  it("are not read from its fence once its drawing has none, until it takes the drawing back", async () => {
    const { sheet, blocks } = pageOf(FENCE("secreto"));
    await drawings[0]({ svg: SVG('<rect width="9"/>') });
    expect(hitsIn(sheet, "secreto")).toHaveLength(0);
    await drawings[0]({ svg: null });
    expect(hitsIn(sheet, "secreto")).toEqual([{ drawn: blocks[0], label: 0, from: 0, to: 7 }]);
  });

  it("are not found in a block the page does not show", () => {
    const { sheet, blocks } = pageOf(FENCE("uva"));
    blocks[0].checkVisibility = () => false;
    expect(hitsIn(sheet, "uva")).toHaveLength(0);
  });

  it("leave no mark on a block once the next words are not in it, or there are none", () => {
    const { sheet, blocks } = pageOf(`<p>pera</p>${FENCE("uva")}`);
    const seeker = pageSeeker(sheet);
    seeker.seek("uva");
    expect(marks(blocks)).toEqual(["here"]);
    expect(seeker.seek("pera")).toEqual({ at: 1, of: 1 });
    expect(marks(blocks)).toEqual([null]);
    seeker.seek("uva");
    expect(seeker.seek("nada")).toEqual({ at: 0, of: 0 });
    expect(marks(blocks)).toEqual([null]);
  });

  it("outline the block with the page's own rules, even where nothing can be highlighted", () => {
    const { sheet } = pageOf(FENCE("uva"));
    pageSeeker(sheet);
    const rules = document.getElementById("tisty-seeking")?.textContent;
    expect(rules).toContain('[data-sought="here"]');
    expect(rules).toContain("@media screen");
  });

  it("choose the block shown when the search is closed with a choice, and drop every mark", () => {
    const { sheet, blocks } = pageOf(`${FENCE("uva")}${FENCE("uva")}`);
    const seeker = pageSeeker(sheet);
    seeker.seek("uva");
    seeker.step(1);
    seeker.done(true);
    expect(marks(blocks)).toEqual([null, null]);
    const range = document.getSelection()?.getRangeAt(0) as Range;
    expect(range.startContainer).toBe(sheet);
    expect(range.startOffset).toBe(1);
    expect(range.endOffset).toBe(2);
  });

  it("choose nothing when the search is closed without a choice", () => {
    const { sheet, blocks } = pageOf(FENCE("uva"));
    const seeker = pageSeeker(sheet);
    seeker.seek("uva");
    seeker.done(false);
    expect(marks(blocks)).toEqual([null]);
    expect(document.getSelection()?.rangeCount).toBe(0);
  });

  it("copy as its fence while it is marked, and carry no mark along", () => {
    const { sheet, blocks } = pageOf(FENCE("uva"));
    const plain = copiedAs("", chosenWhole(blocks));
    pageSeeker(sheet).seek("uva");
    expect(marks(blocks)).toEqual(["here"]);
    const marked = copiedAs("", chosenWhole(blocks));
    expect(marked).toEqual(plain);
    expect(marked.plain).toContain("```chart\nuva\n```");
    expect(marked.html).not.toContain("data-sought");
  });
});

const PAGE = `<p>uva</p>${FENCE("x")}`;

function Sheet() {
  const room = useRef<HTMLDivElement>(null);
  const finder = usePageFinder(
    room,
    () => window,
    () => null,
  );
  return (
    <div ref={room}>
      {finder}
      <article className="page" />
    </div>
  );
}

const searched = async (words: string) => {
  render(<Sheet />);
  (document.querySelector(".page") as Element).innerHTML = PAGE;
  pluginBlocks(document, [charts]);
  act(() => {
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "f", code: "KeyF", ctrlKey: true, cancelable: true }),
    );
  });
  const field = screen.getByRole("searchbox");
  fireEvent.change(field, { target: { value: words } });
  return { field, block: document.querySelector("figure.plugin-block") as HTMLElement };
};

const drawnLate = async (svg: string) => {
  await act(async () => {
    await drawings[0]({ svg });
    await vi.advanceTimersByTimeAsync(200);
  });
};

describe("Tisty's own search over a plugin's block", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("counts again when the block gives its drawing with the search open", async () => {
    const { block } = await searched("mango");
    expect(screen.getByText(t("seekNone"))).toBeTruthy();
    await drawnLate(LABELS("mango", "mango"));
    expect(screen.getByText("1 of 2")).toBeTruthy();
    expect(block.getAttribute("data-sought")).toBe("here");
    await drawnLate(LABELS("kiwi"));
    expect(screen.getByText(t("seekNone"))).toBeTruthy();
    expect(block.hasAttribute("data-sought")).toBe(false);
  });

  it("chooses the block on Escape, after Enter has stepped to it", async () => {
    const { field, block } = await searched("uva");
    await drawnLate(LABELS("uva"));
    fireEvent.keyDown(field, { key: "Enter" });
    expect(screen.getByText("2 of 2")).toBeTruthy();
    expect(block.getAttribute("data-sought")).toBe("here");
    fireEvent.keyDown(field, { key: "Escape" });
    expect(block.hasAttribute("data-sought")).toBe(false);
    const range = document.getSelection()?.getRangeAt(0) as Range;
    expect(range.startContainer.childNodes[range.startOffset]).toBe(block);
  });

  it("drops the mark when it is closed with its button", async () => {
    const { block } = await searched("uva");
    await drawnLate(LABELS("uva"));
    fireEvent.click(screen.getByRole("button", { name: t("seekNext") }));
    expect(block.getAttribute("data-sought")).toBe("here");
    fireEvent.click(screen.getByRole("button", { name: t("seekClose") }));
    expect(block.hasAttribute("data-sought")).toBe(false);
  });
});
