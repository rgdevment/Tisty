import type { Look } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import en from "../src/words/own.en.json";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  call: vi.fn(),
  onLook: vi.fn(),
  onChanged: vi.fn(),
}));
const drawn = vi.hoisted(() => ({ drawing: vi.fn() }));
vi.mock("../src/bridge", () => bridge);
vi.mock("../src/drawing", () => ({ ...drawn, fontNow: () => "Inter" }));

const FLOW = "flowchart TD\n  A --> B\n";
const SEQUENCE = "sequenceDiagram\n  A->>B: hola\n";
const THREE = "flowchart TD\n  A --> B\n  B --> C\n";
const SVG = '<svg viewBox="0 0 160 50"><text>drawn</text></svg>';

const look = (dark: boolean) => ({ theme: {}, dark, language: "en" }) as unknown as Look;

let heard: ((look: Look) => void) | undefined;
let changed: ((source: string) => void) | undefined;
let resized: (() => void) | undefined;
let tall = 120.4;
let wide = 100;
let answers: Record<string, unknown>;

const sizes = () =>
  bridge.call.mock.calls.filter(([method]) => method === "block.resize").map(([, args]) => args);
const lastSize = () => sizes().at(-1);
const told = (method: string) =>
  bridge.call.mock.calls.filter(([name]) => name === method).map(([, args]) => args);

beforeEach(() => {
  vi.resetModules();
  document.body.replaceChildren();
  document.documentElement.removeAttribute("data-theme");
  heard = undefined;
  changed = undefined;
  resized = undefined;
  tall = 120.4;
  wide = 100;
  answers = { "block.get": { source: FLOW, opens: true }, "ui.save": { answer: "done" } };
  for (const one of [...Object.values(bridge), ...Object.values(drawn)]) one.mockReset();
  bridge.hello.mockResolvedValue({ look: look(false) });
  bridge.onLook.mockImplementation((hear: (look: Look) => void) => {
    heard = hear;
  });
  bridge.onChanged.mockImplementation((hear: (source: string) => void) => {
    changed = hear;
  });
  bridge.call.mockImplementation(async (method: string) => answers[method] ?? null);
  drawn.drawing.mockResolvedValue(SVG);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(hear: () => void) {
        resized = hear;
      }
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    const height = this.matches("figure.diagram") ? tall : 30;
    return {
      left: 24,
      right: 124,
      top: 40,
      bottom: 70,
      width: wide,
      height,
      x: 24,
      y: 40,
    } as DOMRect;
  });
  vi.spyOn(HTMLElement.prototype, "offsetTop", "get").mockReturnValue(74);
  vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(200);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const started = async (source = FLOW, opens = true) => {
  answers["block.get"] = { source, opens };
  await import("../src/block");
  await vi.waitFor(() => expect(drawn.drawing).toHaveBeenCalled());
  await vi.waitFor(() => expect(document.querySelector(".diagram-sheet")?.innerHTML).not.toBe(""));
};

const buttons = () => [...document.querySelectorAll<HTMLButtonElement>(".diagram-bar > button")];
const exporting = () => buttons()[0];
const opening = () => buttons()[1];
const menu = () => document.querySelector<HTMLElement>('[role="menu"]');
const rows = () => [...document.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')];
const said = () => document.querySelector(".diagram-bar output")?.textContent;
const key = (name: string) =>
  document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true }));
const flush = () => new Promise<void>((done) => setTimeout(done, 0));

describe("the block as it starts", () => {
  it("reads its block, wears the look and draws it in its place", async () => {
    await started();

    expect(bridge.call).toHaveBeenCalledWith("block.get", {});
    expect(drawn.drawing).toHaveBeenCalledWith(FLOW, false);
    expect(document.documentElement.dataset.theme).toBe("light");
    const figure = document.querySelector("figure.diagram");
    expect(figure?.classList.contains("drawn")).toBe(true);
    expect(figure?.querySelector(".diagram-sheet")?.innerHTML).toBe(SVG);
    expect(buttons().map((one) => one.textContent)).toEqual([en.export, en.open]);
  });

  it("shows its buttons without a fade until the pointer first leaves the page", async () => {
    await started();
    const fresh = () => document.querySelector("figure.diagram")?.classList.contains("fresh");
    expect(fresh()).toBe(true);

    document.documentElement.dispatchEvent(new MouseEvent("pointerleave"));

    expect(fresh()).toBe(false);
  });

  it("leaves out the open button when the page cannot open the block's window", async () => {
    await started(FLOW, false);

    expect(buttons().map((one) => one.textContent)).toEqual([en.export]);
  });

  it("draws in the dark when the look is dark", async () => {
    bridge.hello.mockResolvedValue({ look: look(true) });

    await started();

    expect(drawn.drawing).toHaveBeenCalledWith(FLOW, true);
  });

  it("shows its code when the words draw nothing", async () => {
    drawn.drawing.mockResolvedValue(null);

    await started(SEQUENCE);
    await flush();

    const figure = document.querySelector("figure.diagram");
    expect(figure?.classList.contains("drawn")).toBe(false);
    expect(figure?.querySelector(".diagram-sheet > pre > code")?.textContent).toBe(SEQUENCE);
  });

  it("draws again on a new look, and shows the last look asked for even when drawings land late", async () => {
    await started();
    const later: ((svg: string | null) => void)[] = [];
    drawn.drawing.mockImplementation(() => new Promise<string | null>((done) => later.push(done)));

    heard?.(look(true));
    heard?.(look(false));
    expect(document.documentElement.dataset.theme).toBe("light");
    await vi.waitFor(() => expect(later).toHaveLength(2));
    later[1]('<svg id="light"></svg>');
    await flush();
    later[0]('<svg id="dark"></svg>');
    await flush();

    expect(drawn.drawing.mock.calls.map(([, dark]) => dark)).toEqual([false, true, false]);
    expect(document.querySelector(".diagram-sheet")?.innerHTML).toBe('<svg id="light"></svg>');
  });

  it("changes from the drawing to its code when a new look cannot draw it", async () => {
    await started();
    drawn.drawing.mockResolvedValue(null);

    heard?.(look(true));
    await vi.waitFor(() =>
      expect(document.querySelector(".diagram-sheet > pre > code")?.textContent).toBe(FLOW),
    );

    expect(document.querySelector("figure.diagram")?.classList.contains("drawn")).toBe(false);
    expect(document.documentElement.dataset.theme).toBe("dark");
  });
});

describe("the height it asks for", () => {
  it("is the figure's, rounded up, each time it is resized", async () => {
    await started();

    resized?.();
    expect(lastSize()).toEqual({ height: 121 });
    tall = 90;
    resized?.();
    expect(lastSize()).toEqual({ height: 90 });
  });

  it("is told once drawn, also when the engine tells no change of size", async () => {
    await started();
    await flush();

    expect(lastSize()).toEqual({ height: 121 });
  });

  it("waits to draw until it has room, since words with nothing laid out measure nothing", async () => {
    wide = 0;
    answers["block.get"] = { source: SEQUENCE, opens: true };
    await import("../src/block");
    await vi.waitFor(() => expect(resized).toBeDefined());
    resized?.();
    await flush();
    expect(drawn.drawing).not.toHaveBeenCalled();
    expect(sizes()).toEqual([]);

    changed?.(THREE);
    await flush();
    wide = 100;
    resized?.();
    await vi.waitFor(() => expect(drawn.drawing).toHaveBeenCalled());

    expect(drawn.drawing.mock.calls).toEqual([[THREE, false]]);
  });

  it("does not fail when Tisty refuses it", async () => {
    await started();
    bridge.call.mockRejectedValue(new Error("refused"));

    resized?.();
    await flush();

    expect(sizes()).not.toHaveLength(0);
  });
});

describe("when Tisty holds the frame shorter than the drawing", () => {
  const room = (height: number) => {
    Object.defineProperty(window, "innerHeight", {
      value: height,
      configurable: true,
      writable: true,
    });
    window.dispatchEvent(new Event("resize"));
  };
  const scrolls = () => document.body.style.overflowY;
  const settled = () => vi.advanceTimersByTimeAsync(300);

  it("scrolls the body down, and stops once a resize gives it the room", async () => {
    await started();
    room(80);
    resized?.();
    await settled();
    expect(lastSize()).toEqual({ height: 121 });
    expect(scrolls()).toBe("auto");

    room(200);
    expect(scrolls()).toBe("");
  });

  it("leaves the body alone when the frame is as tall as the drawing", async () => {
    await started();
    room(400);

    resized?.();
    await settled();

    expect(scrolls()).toBe("");
  });
});

describe("the open button", () => {
  it("asks Tisty to open the block's window, and lets it refuse", async () => {
    await started();

    opening().click();
    expect(bridge.call).toHaveBeenCalledWith("block.open", {});

    bridge.call.mockRejectedValue(new Error("refused"));
    opening().click();
    await flush();
  });
});

describe("the export menu", () => {
  const open = async () => {
    await started();
    exporting().click();
    return menu() as HTMLElement;
  };

  it("opens under its button with a row for each way out and a copy apart", async () => {
    const card = await open();

    expect(exporting().getAttribute("aria-haspopup")).toBe("menu");
    expect(card.getAttribute("aria-label")).toBe(en.export);
    expect(rows().map((one) => one.textContent)).toEqual([
      en.pngClear,
      en.pngLight,
      en.pngDark,
      en.jpgLight,
      en.jpgDark,
      en.svg,
      en.copyImage,
    ]);
    expect(card.querySelectorAll("hr")).toHaveLength(1);
    expect(card.querySelector("hr")?.nextElementSibling?.textContent).toBe(en.copyImage);
    expect(document.activeElement).toBe(rows()[0]);
    expect(card.style.left).toBe("24px");
    expect(card.style.top).toBe("74px");
  });

  it("asks for room while open, and gives it back once closed", async () => {
    await open();
    expect(lastSize()).toEqual({ height: 282 });

    key("Escape");
    expect(lastSize()).toEqual({ height: 121 });
  });

  it("is walked with the arrows, Home and End, and wraps at both ends", async () => {
    await open();
    const at = () => rows().indexOf(document.activeElement as HTMLButtonElement);

    key("ArrowDown");
    expect(at()).toBe(1);
    key("ArrowUp");
    key("ArrowUp");
    expect(at()).toBe(6);
    key("ArrowDown");
    expect(at()).toBe(0);
    key("End");
    expect(at()).toBe(6);
    key("Home");
    expect(at()).toBe(0);
  });

  it("closes with Escape and returns to its button, as it does with Tab", async () => {
    await open();
    key("Escape");
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(exporting());

    exporting().click();
    expect(menu()).not.toBeNull();
    key("Tab");
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(exporting());
  });

  it("closes on a press outside or when the window loses focus, and not on a press inside", async () => {
    const card = await open();

    card.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(menu()).not.toBeNull();
    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(menu()).toBeNull();
    expect(lastSize()).toEqual({ height: 121 });

    exporting().click();
    window.dispatchEvent(new Event("blur"));
    expect(menu()).toBeNull();
  });

  it("leaves nothing listening once closed", async () => {
    await open();
    key("Escape");
    const asked = sizes().length;

    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    window.dispatchEvent(new Event("blur"));

    expect(sizes()).toHaveLength(asked);
  });

  it("saves a file the way its row says, with no name since Tisty names it, and says it was saved", async () => {
    await open();

    rows()[1].click();
    await vi.waitFor(() => expect(said()).toBe(en.exported));

    const [, asked] = bridge.call.mock.calls.find(([method]) => method === "ui.save") ?? [];
    expect(Object.keys(asked).sort()).toEqual(["kind", "text"]);
    expect(asked.kind).toBe("png");
    expect(asked.text).toContain("<svg");
    expect(menu()).toBeNull();
  });

  it.each([
    [0, "png", false, false],
    [1, "png", false, true],
    [2, "png", true, true],
    [3, "jpg", false, true],
    [4, "jpg", true, true],
    [5, "svg", false, false],
  ])("row %i asks for a %s, dark %s, on a ground %s", async (row, kind, dark, ground) => {
    await open();
    const sheet = (await import("../src/studio/read")).PALETTES[dark ? "dark" : "light"].sheet;

    rows()[row].click();
    await vi.waitFor(() => expect(bridge.call).toHaveBeenCalledWith("ui.save", expect.anything()));

    const [, asked] = bridge.call.mock.calls.find(([method]) => method === "ui.save") ?? [];
    expect(asked.kind).toBe(kind);
    expect(asked.text.includes(`<rect width="100%" height="100%" fill="${sheet}"/>`)).toBe(ground);
  });

  it("says nothing when the person leaves the dialog without saving", async () => {
    await open();
    answers["ui.save"] = { answer: "declined" };

    rows()[5].click();
    await vi.waitFor(() => expect(bridge.call).toHaveBeenCalledWith("ui.save", expect.anything()));
    await flush();

    expect(said()).toBe("");
  });

  it("says it did not work when Tisty refuses the file, and for a little while only", async () => {
    await open();
    bridge.call.mockRejectedValue(new Error("refused"));
    rows()[5].click();
    await vi.waitFor(() => expect(said()).toBe(en.notExported));

    vi.advanceTimersByTime(2_500);
    expect(said()).toBe("");
  });

  it("says it did not work for words only Mermaid draws when it draws nothing", async () => {
    drawn.drawing.mockResolvedValue(null);
    await started(SEQUENCE);
    exporting().click();

    rows()[5].click();
    await vi.waitFor(() => expect(said()).toBe(en.notExported));

    expect(bridge.call).not.toHaveBeenCalledWith("ui.save", expect.anything());
  });

  it("copies the image on the ground of the theme it was copied in, and says it was copied", async () => {
    bridge.hello.mockResolvedValue({ look: look(true) });
    await open();
    const sheet = (await import("../src/studio/read")).PALETTES.dark.sheet;

    rows()[6].click();
    await vi.waitFor(() => expect(said()).toBe(en.copiedImage));

    const [, asked] = bridge.call.mock.calls.find(([method]) => method === "ui.copy") ?? [];
    expect(Object.keys(asked)).toEqual(["png"]);
    expect(asked.png).toContain(`<rect width="100%" height="100%" fill="${sheet}"/>`);
  });

  it("says it did not work when Tisty refuses the copy", async () => {
    await open();
    bridge.call.mockImplementation(async (method: string) => {
      if (method === "ui.copy") throw new Error("refused");
      return null;
    });

    rows()[6].click();

    await vi.waitFor(() => expect(said()).toBe(en.notExported));
  });
});

describe("the picture it tells Tisty", () => {
  const pictures = () => told("block.setDrawing") as { svg: string | null }[];
  const landed = (count: number) => vi.waitFor(() => expect(pictures()).toHaveLength(count));

  it("tells a copy of what is on the page, sized by its box, with no ground when light", async () => {
    await started();
    await landed(1);

    const shot = new DOMParser().parseFromString(pictures()[0].svg ?? "", "image/svg+xml");
    const svg = shot.documentElement;
    expect(svg.getAttribute("width")).toBe("160");
    expect(svg.getAttribute("height")).toBe("50");
    expect(svg.querySelector("text")?.textContent).toBe("drawn");
    expect(svg.querySelector("rect")).toBeNull();
    expect(drawn.drawing).toHaveBeenCalledTimes(1);
  });

  it("brings its ground first when the look is dark, since Tisty shows it on white", async () => {
    bridge.hello.mockResolvedValue({ look: look(true) });

    await started();
    await landed(1);

    const svg = new DOMParser().parseFromString(
      pictures()[0].svg ?? "",
      "image/svg+xml",
    ).documentElement;
    const ground = svg.firstElementChild;
    expect(ground?.tagName).toBe("rect");
    expect(ground?.getAttribute("fill")).toBeTruthy();
    expect(["x", "y", "width", "height"].map((one) => ground?.getAttribute(one))).toEqual([
      "0",
      "0",
      "160",
      "50",
    ]);
    expect(svg.querySelector("text")?.textContent).toBe("drawn");
    expect(drawn.drawing).toHaveBeenCalledTimes(1);
  });

  it("tells null when the words draw nothing", async () => {
    drawn.drawing.mockResolvedValue(null);

    await started(SEQUENCE);
    await landed(1);

    expect(pictures()).toEqual([{ svg: null }]);
  });

  it("tells again after each new look, and only the last of drawings that land late", async () => {
    await started();
    await landed(1);
    const later: ((svg: string | null) => void)[] = [];
    drawn.drawing.mockImplementation(() => new Promise<string | null>((done) => later.push(done)));

    heard?.(look(true));
    heard?.(look(false));
    await vi.waitFor(() => expect(later).toHaveLength(2));
    later[1]('<svg id="light"></svg>');
    await flush();
    later[0]('<svg id="dark"></svg>');
    await flush();
    await flush();

    expect(pictures()).toHaveLength(2);
  });

  it("goes on when Tisty refuses it, and when the picture cannot be made", async () => {
    bridge.call.mockImplementation(async (method: string) => {
      if (method === "block.setDrawing") throw new Error("refused");
      return answers[method] ?? null;
    });

    await started();
    await landed(1);

    expect(document.querySelector("figure.diagram")?.classList.contains("drawn")).toBe(true);
  });
});

describe("the presses it tells Tisty", () => {
  const sheet = () => document.querySelector(".diagram-sheet") as HTMLElement;
  const click = (detail: number) =>
    sheet().dispatchEvent(new MouseEvent("click", { bubbles: true, detail }));
  const presses = () => told("block.open").filter((args) => "clicks" in (args as object));

  it("tells one press for a click and does nothing else itself", async () => {
    await started();

    click(1);

    expect(presses()).toEqual([{ clicks: 1 }]);
  });

  it("tells two presses for a double click, and not one for its second click", async () => {
    await started();

    click(1);
    click(2);
    sheet().dispatchEvent(new MouseEvent("dblclick", { bubbles: true, detail: 2 }));

    expect(presses()).toEqual([{ clicks: 1 }, { clicks: 2 }]);
  });

  it("tells nothing for a click that ends words the person selected", async () => {
    await started();
    getSelection()?.selectAllChildren(sheet());
    expect(getSelection()?.isCollapsed).toBe(false);

    click(1);

    expect(presses()).toEqual([]);
  });

  it("clears the selection a double click made before it tells", async () => {
    await started();
    getSelection()?.selectAllChildren(sheet());

    sheet().dispatchEvent(new MouseEvent("dblclick", { bubbles: true, detail: 2 }));

    expect(getSelection()?.isCollapsed).toBe(true);
    expect(presses()).toEqual([{ clicks: 2 }]);
  });

  it("tells nothing for a press on its bar", async () => {
    await started();

    exporting().dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 1 }));
    opening().dispatchEvent(new MouseEvent("dblclick", { bubbles: true, detail: 2 }));

    expect(presses()).toEqual([]);
  });

  it("does not fail when Tisty refuses the press", async () => {
    await started();
    bridge.call.mockRejectedValue(new Error("denied"));

    click(1);
    await flush();

    expect(presses()).toEqual([{ clicks: 1 }]);
  });
});

describe("the words Tisty says are being written in its place", () => {
  const heardOf = (now: string) => changed?.(now);

  it("listens for them once, as it starts", async () => {
    await started();

    expect(bridge.onChanged).toHaveBeenCalledTimes(1);
    expect(changed).toBeTypeOf("function");
  });

  it("draws them and tells the picture they make", async () => {
    await started();
    await vi.waitFor(() => expect(told("block.setDrawing")).toHaveLength(1));
    drawn.drawing.mockResolvedValue('<svg id="new"></svg>');

    heardOf(THREE);

    await vi.waitFor(() => expect(told("block.setDrawing")).toHaveLength(2));
    expect(drawn.drawing).toHaveBeenCalledWith(THREE, false);
    expect(document.querySelector(".diagram-sheet")?.innerHTML).toBe('<svg id="new"></svg>');
    expect(told("block.setDrawing")[1].svg).toContain('id="new"');
  });

  it("leaves the last drawing, and tells nothing, for words that draw nothing", async () => {
    await started();
    await vi.waitFor(() => expect(told("block.setDrawing")).toHaveLength(1));
    drawn.drawing.mockResolvedValue(null);

    heardOf("flowchart TD\n  A -->");
    await flush();
    await flush();

    expect(drawn.drawing).toHaveBeenCalledTimes(2);
    expect(document.querySelector(".diagram-sheet")?.innerHTML).toBe(SVG);
    expect(document.querySelector("figure.diagram")?.classList.contains("drawn")).toBe(true);
    expect(told("block.setDrawing")).toHaveLength(1);
  });

  it("keeps those words for a new look, which then draws nothing as code", async () => {
    await started();
    drawn.drawing.mockResolvedValue(null);
    heardOf("flowchart TD\n  A -->");
    await flush();

    heard?.(look(true));

    await vi.waitFor(() =>
      expect(document.querySelector(".diagram-sheet > pre > code")?.textContent).toBe(
        "flowchart TD\n  A -->",
      ),
    );
    expect(drawn.drawing).toHaveBeenLastCalledWith("flowchart TD\n  A -->", true);
    expect(told("block.setDrawing").at(-1)).toEqual({ svg: null });
  });

  it("exports the words it was last told", async () => {
    await started();
    heardOf(SEQUENCE);
    await flush();

    exporting().click();
    rows()[5].click();
    await vi.waitFor(() => expect(told("ui.save")).toHaveLength(1));

    expect(drawn.drawing).toHaveBeenCalledWith(SEQUENCE, false);
  });
});
