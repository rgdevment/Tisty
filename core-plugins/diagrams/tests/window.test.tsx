import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { fireEvent, screen } from "@testing-library/dom";
import type { Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import manifest from "../manifest.json";
import en from "../src/words/own.en.json";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  call: vi.fn(),
  onLook: vi.fn(),
  onDecided: vi.fn(),
  onCommand: vi.fn(),
  Refused: class Refused extends Error {
    readonly code: string;

    constructor(code: string) {
      super(code);
      this.code = code;
    }
  },
}));
const drawn = vi.hoisted(() => ({ drawing: vi.fn() }));
vi.mock("../src/bridge", () => bridge);
vi.mock("../src/drawing", () => ({ ...drawn, fontNow: () => "Inter" }));

import { dictionaryOf, sayIn } from "../src/studio/words";
import { DiagramWindow } from "../src/window";

const say = sayIn(dictionaryOf("en"));

// Drawn with the React the window itself loads, which in a checkout with its packages installed is not the app's.
const reactOf = async <T,>(name: string): Promise<T> => {
  const from = createRequire(join(import.meta.dirname, "../src/window.tsx"));
  const loaded = await import(/* @vite-ignore */ pathToFileURL(from.resolve(name)).href);
  return (loaded.default ?? loaded) as T;
};
const { act } = await reactOf<typeof import("react")>("react");
const { createRoot } = await reactOf<typeof import("react-dom/client")>("react-dom/client");
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const SEQUENCE = "sequenceDiagram\n  A->>B: hola\n";
const FLOW = "flowchart TD\n  A --> B\n";
const SVG = '<svg viewBox="0 0 160 50"><text>drawn</text></svg>';

type Pending = { done: (value: unknown) => void; fail: (why: Error) => void };
let held: Pending[];
let decided: ((said: { answer: string; source: string }) => void) | undefined;
let commanded: (asked: { command: string; left?: number }) => Promise<unknown>;

const called = (method: string) =>
  bridge.call.mock.calls.filter(([name]) => name === method).map(([, args]) => args);

beforeEach(() => {
  held = [];
  decided = undefined;
  for (const one of [
    bridge.hello,
    bridge.call,
    bridge.onLook,
    bridge.onDecided,
    bridge.onCommand,
    ...Object.values(drawn),
  ])
    one.mockReset();
  bridge.onDecided.mockImplementation((hear: typeof decided) => {
    decided = hear;
  });
  bridge.onCommand.mockImplementation((hear: typeof commanded) => {
    commanded = hear;
  });
  bridge.call.mockResolvedValue(null);
  drawn.drawing.mockResolvedValue(SVG);
});

let root: Root | undefined;

afterEach(async () => {
  await act(async () => void fireEvent.keyDown(window, { key: "Escape" }));
  await act(async () => root?.unmount());
  root = undefined;
  document.body.replaceChildren();
});

const holding = () =>
  bridge.call.mockImplementation((method: string) =>
    method === "block.update"
      ? new Promise((done, fail) => held.push({ done, fail }))
      : Promise.resolve(null),
  );

const shown = async (source = SEQUENCE, dark = false, asks = false) => {
  const into = document.createElement("div");
  document.body.append(into);
  root = createRoot(into);
  await act(async () => root?.render(<DiagramWindow source={source} dark={dark} asks={asks} />));
};
const click = (one: HTMLElement) => act(async () => void fireEvent.click(one));
const text = () => screen.getByLabelText<HTMLTextAreaElement>(say("diagramText"));
type Item = { kind: string; id: string; active?: boolean; disabled?: boolean };
const items = () => (called("ui.setItems").at(-1) as { items: Item[] }).items;
const nothingToSave = () => items().find((one) => one.id === "save")?.disabled;
const kinds = () => items().flatMap((one) => (one.active ? [one.id] : []));
const save = () => act(async () => void (await commanded({ command: "save" })));
const exporting = async (left = 40) => {
  const closed = vi.fn();
  await act(async () => void commanded({ command: "export", left }).then(closed));
  return closed;
};
const holds = () => (called("block.hold").at(-1) as { source: string | null }).source;
const typed = (words: string) =>
  act(async () => void fireEvent.change(text(), { target: { value: words } }));
const pressed = async (init: KeyboardEventInit) => {
  const event = new KeyboardEvent("keydown", { cancelable: true, bubbles: true, ...init });
  await act(async () => void window.dispatchEvent(event));
  return event;
};

describe("the window's words about what is written", () => {
  it("tells Tisty there is nothing to save and the kind it holds, and draws no header", async () => {
    await shown();

    expect(nothingToSave()).toBe(true);
    expect(text().value).toBe(SEQUENCE);
    expect(kinds()).toEqual(["kind-other"]);
    expect(document.querySelector("header")).toBeNull();
    for (const word of [en.saved, en.saving, en.save, en.export])
      expect(document.body.textContent).not.toContain(word);
    expect(called("block.hold")).toEqual([{ source: null }]);
  });

  it("says it is not saved yet once the text changes, and holds the text until it matches", async () => {
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;

    await typed(words);
    expect(nothingToSave()).toBe(false);
    await vi.waitFor(() =>
      expect(called("block.hold")).toEqual([{ source: null }, { source: words }]),
    );

    await typed(SEQUENCE);
    expect(nothingToSave()).toBe(true);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
    expect(called("block.hold")).toHaveLength(3);
  });

  it("reads the text as Rust writes it back, so a closing line break is not a change", async () => {
    await shown("sequenceDiagram\n  A->>B: hola");

    await typed("sequenceDiagram\n  A->>B: hola\n");

    expect(nothingToSave()).toBe(true);
    expect(called("block.hold")).toEqual([{ source: null }]);
  });

  it("names the kind it holds as the text goes from one to another", async () => {
    await shown(FLOW);
    expect(kinds()).toEqual(["kind-flowchart"]);

    await typed(SEQUENCE);

    expect(kinds()).toEqual(["kind-other"]);
  });
});

describe("saving", () => {
  it("writes the text once, offers no save meanwhile and is saved after", async () => {
    holding();
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;
    await typed(words);

    await save();
    await save();
    expect(called("block.update")).toEqual([{ source: words }]);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBe(words);

    await act(async () => held[0].done(null));

    expect(nothingToSave()).toBe(true);
    expect(called("block.update")).toHaveLength(1);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
  });

  it("writes with Control and S, and keeps the browser from saving the page", async () => {
    await shown();
    await typed(`${SEQUENCE}  B->>A: adios\n`);

    const event = await pressed({ key: "s", code: "KeyS", ctrlKey: true });

    expect(event.defaultPrevented).toBe(true);
    await vi.waitFor(() =>
      expect(called("block.update")).toEqual([{ source: `${SEQUENCE}  B->>A: adios\n` }]),
    );
  });

  it("writes with the key pressed on a layout that writes no Latin letter", async () => {
    await shown();
    await typed(`${SEQUENCE}  B->>A: adios\n`);

    await pressed({ key: "ы", code: "KeyS", ctrlKey: true });

    await vi.waitFor(() => expect(called("block.update")).toHaveLength(1));
  });

  it("writes nothing when nothing changed, with another key or without the command key", async () => {
    await shown();
    await pressed({ key: "s", code: "KeyS", ctrlKey: true });
    await typed(`${SEQUENCE}  B->>A: adios\n`);
    await pressed({ key: "d", code: "KeyD", ctrlKey: true });
    const plain = await pressed({ key: "s", code: "KeyS" });
    await act(async () => {});

    expect(plain.defaultPrevented).toBe(false);
    expect(called("block.update")).toHaveLength(0);
  });

  it("writes only once while it is writing, however many times S is pressed", async () => {
    holding();
    await shown();
    await typed(`${SEQUENCE}  B->>A: adios\n`);

    await pressed({ key: "s", code: "KeyS", ctrlKey: true });
    await pressed({ key: "s", code: "KeyS", ctrlKey: true });
    await act(async () => held[0].done(null));
    await pressed({ key: "s", code: "KeyS", ctrlKey: true });

    expect(called("block.update")).toHaveLength(1);
  });

  it("says when a write is refused, stays unsaved and lets it be tried again", async () => {
    holding();
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;
    await typed(words);

    await save();
    await act(async () => held[0].fail(new bridge.Refused("failed")));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(nothingToSave()).toBe(false);
    expect(called("block.hold").at(-1)).toEqual({ source: words });

    await save();
    expect(screen.queryByRole("alert")).toBeNull();
    await act(async () => held[1].done(null));

    expect(nothingToSave()).toBe(true);
    expect(holds()).toBeNull();
    expect(called("block.update")).toEqual([{ source: words }, { source: words }]);
  });

  it("is saved against the text written, not the one typed while it was being written", async () => {
    holding();
    await shown();
    await typed(`${SEQUENCE}  B->>A: one\n`);

    await save();
    await typed(`${SEQUENCE}  B->>A: two\n`);
    await act(async () => held[0].done(null));

    expect(nothingToSave()).toBe(false);
    expect(holds()).toBe(`${SEQUENCE}  B->>A: two\n`);
  });
});

describe("saving where Tisty asks the person first", () => {
  const MINE = `${SEQUENCE}  B->>A: mine\n`;
  const THEIRS = `${SEQUENCE}  B->>A: theirs\n`;
  const decide = (answer: string, source: string) =>
    act(async () => void decided?.({ answer, source }));
  const proposals = () => called("block.propose");

  it("proposes the text and never writes it, and offers no save until Tisty says what was decided", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);

    await save();
    await save();

    expect(proposals()).toEqual([{ source: MINE }]);
    expect(called("block.update")).toEqual([]);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBe(MINE);
  });

  it("is saved once the person accepts", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await save();

    await decide("done", MINE);

    expect(nothingToSave()).toBe(true);
    expect(text().value).toBe(MINE);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
  });

  it("stays unsaved and can propose again once the person refuses over the same words", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await save();

    await decide("declined", SEQUENCE);

    expect(nothingToSave()).toBe(false);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    await save();
    expect(proposals()).toEqual([{ source: MINE }, { source: MINE }]);
  });

  it("offers the document's words when the refusal says other words", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await save();

    await decide("declined", THEIRS);

    expect(nothingToSave()).toBe(true);
    expect(holds()).toBe(MINE);
    expect(screen.getByRole("alert").textContent).toBe(en.moved);
    expect(text().value).toBe(MINE);
    expect(screen.getByRole<HTMLButtonElement>("button", { name: en.keepMine }).disabled).toBe(
      false,
    );
    expect(screen.getByRole<HTMLButtonElement>("button", { name: en.takeTheirs }).disabled).toBe(
      false,
    );
  });

  it("takes the document's words, with nothing left to save and nothing proposed", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await save();
    await decide("declined", THEIRS);

    await click(screen.getByRole("button", { name: en.takeTheirs }));

    expect(text().value).toBe(THEIRS);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    expect(proposals()).toHaveLength(1);
  });

  it("proposes its own again when asked to save mine over it, and is saved once accepted", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await save();
    await decide("declined", THEIRS);

    await click(screen.getByRole("button", { name: en.keepMine }));

    expect(proposals()).toEqual([{ source: MINE }, { source: MINE }]);
    expect(called("block.update")).toEqual([]);
    expect(holds()).toBe(MINE);
    await decide("done", MINE);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBeNull();
    expect(screen.queryByText(en.moved)).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
  });

  it("writes with Control and S by proposing", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);

    await pressed({ key: "s", ctrlKey: true });

    expect(proposals()).toEqual([{ source: MINE }]);
    expect(called("block.update")).toEqual([]);
  });

  it("says it could not be saved and stays unsaved when the proposal is refused", async () => {
    bridge.call.mockImplementation((method: string) =>
      method === "block.propose"
        ? Promise.reject(new bridge.Refused("failed"))
        : Promise.resolve(null),
    );
    await shown(SEQUENCE, false, true);
    await typed(MINE);

    await save();

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(nothingToSave()).toBe(false);
  });

  it("goes on as before without asks, writing and never proposing", async () => {
    await shown(SEQUENCE, false, false);
    await typed(MINE);

    await save();

    expect(called("block.update")).toEqual([{ source: MINE }]);
    expect(proposals()).toEqual([]);
    expect(nothingToSave()).toBe(true);
  });
});

describe("a block that changed in its document", () => {
  const MINE = `${SEQUENCE}  B->>A: mine\n`;
  const THEIRS = `${SEQUENCE}  B->>A: theirs\n`;
  const LATER = `${SEQUENCE}  B->>A: later\n`;
  let says: string;

  const refusing = () => {
    says = THEIRS;
    bridge.call.mockImplementation((method: string) => {
      if (method === "block.get") return Promise.resolve({ source: says });
      if (method === "block.update") return new Promise((done, fail) => held.push({ done, fail }));
      return Promise.resolve(null);
    });
  };
  const moved = async (index = 0) =>
    act(async () => held[index].fail(new bridge.Refused("changed")));
  const takeTheirs = () => screen.getByRole<HTMLButtonElement>("button", { name: en.takeTheirs });
  const keepMine = () => screen.getByRole<HTMLButtonElement>("button", { name: en.keepMine });
  const writes = () => called("block.update");
  const asked = async (words = MINE) => {
    refusing();
    await shown();
    await typed(words);
    await save();
    await moved();
  };

  it("asks what the document says, shows the notice and offers both", async () => {
    await asked();

    expect(screen.getByRole("alert").textContent).toBe(en.moved);
    expect(takeTheirs().disabled).toBe(false);
    expect(keepMine().disabled).toBe(false);
    expect(called("block.get")).toEqual([{}]);
    expect(writes()).toEqual([{ source: MINE }]);
    expect(nothingToSave()).toBe(true);
    expect(text().value).toBe(MINE);
    expect(screen.queryByText(en.notSaved)).toBeNull();
    expect(called("block.hold").at(-1)).toEqual({ source: MINE });
  });

  it("sends nothing from Save or Control and S until the person picks", async () => {
    await asked();

    expect(nothingToSave()).toBe(true);
    await save();
    await pressed({ key: "s", code: "KeyS", ctrlKey: true });

    expect(writes()).toHaveLength(1);
    expect(called("block.get")).toHaveLength(1);
  });

  it("offers nothing while no write was refused as changed", async () => {
    await shown();
    await typed(MINE);

    expect(screen.queryByRole("button", { name: en.takeTheirs })).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
  });

  it("loads the document's words when asked, writing nothing and with nothing left to save", async () => {
    await asked();

    await click(takeTheirs());

    expect(text().value).toBe(THEIRS);
    expect(nothingToSave()).toBe(true);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    expect(screen.queryByText(en.moved)).toBeNull();
    expect(writes()).toHaveLength(1);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
  });

  it("writes again once the person goes on from the words they took", async () => {
    await asked();
    await click(takeTheirs());
    const words = `${THEIRS}  A->>B: more\n`;
    await typed(words);

    await save();
    await act(async () => held[1].done(null));

    expect(writes()).toEqual([{ source: MINE }, { source: words }]);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBeNull();
  });

  it("sends its own text again when asked to keep mine, and is saved", async () => {
    await asked();

    await click(keepMine());
    expect(writes()).toEqual([{ source: MINE }, { source: MINE }]);
    expect(holds()).toBe(MINE);
    expect(keepMine().disabled).toBe(true);
    expect(takeTheirs().disabled).toBe(true);
    await act(async () => held[1].done(null));

    expect(nothingToSave()).toBe(true);
    expect(text().value).toBe(MINE);
    expect(screen.queryByText(en.moved)).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
  });

  it("asks again, with the newer words, when the document changes once more", async () => {
    await asked();
    says = LATER;

    await click(keepMine());
    await moved(1);

    expect(screen.getByRole("alert").textContent).toBe(en.moved);
    expect(holds()).toBe(MINE);
    expect(called("block.get")).toHaveLength(2);
    await click(takeTheirs());
    expect(text().value).toBe(LATER);
    expect(nothingToSave()).toBe(true);
    expect(holds()).toBeNull();
  });

  it("says it could not be saved when the document cannot be read after the refusal", async () => {
    refusing();
    await shown();
    await typed(MINE);
    bridge.call.mockImplementation((method: string) => {
      if (method === "block.get") return Promise.reject(new bridge.Refused("failed"));
      if (method === "block.update") return new Promise((done, fail) => held.push({ done, fail }));
      return Promise.resolve(null);
    });
    await save();

    await moved();

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByText(en.moved)).toBeNull();
    expect(nothingToSave()).toBe(false);
  });

  it("says it could not be saved, and offers nothing, for another refusal", async () => {
    refusing();
    await shown();
    await typed(MINE);
    await save();

    await act(async () => held[0].fail(new bridge.Refused("busy")));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    expect(called("block.get")).toEqual([]);
  });

  it("does not take a refusal that is not Tisty's for the document having changed", async () => {
    refusing();
    await shown();
    await typed(MINE);
    await save();

    await act(async () => held[0].fail(Object.assign(new Error("changed"), { code: "changed" })));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
  });
});

describe("what the window tells Tisty's header", () => {
  const sent = () => called("ui.setItems").length;
  const declared = manifest.contributes.bars.map((one) => one.id);

  it("names each kind the manifest declares and whether Save has something to do", async () => {
    await shown(FLOW);

    expect(items()).toEqual([
      { kind: "bar", id: "kind-mindmap", active: false },
      { kind: "bar", id: "kind-erdiagram", active: false },
      { kind: "bar", id: "kind-flowchart", active: true },
      { kind: "bar", id: "kind-classdiagram", active: false },
      { kind: "bar", id: "kind-other", active: false },
      { kind: "bar", id: "save", disabled: true },
    ]);
    for (const one of items()) expect(declared).toContain(one.id);
  });

  it("tells it again only when what it says changes", async () => {
    await shown();
    await typed(`${SEQUENCE}  B->>A: one\n`);
    const before = sent();

    await typed(`${SEQUENCE}  B->>A: two\n`);

    expect(sent()).toBe(before);
  });

  it("goes on working when Tisty takes no items", async () => {
    bridge.call.mockImplementation((method: string) =>
      method === "ui.setItems"
        ? Promise.reject(new bridge.Refused("unknown"))
        : Promise.resolve(null),
    );
    await shown();
    await typed(`${SEQUENCE}  B->>A: adios\n`);

    await save();

    expect(called("block.update")).toHaveLength(1);
  });

  it("answers Save with nothing, and writes the text typed since it opened", async () => {
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;
    await typed(words);
    let answer: unknown = "unset";

    await act(async () => {
      answer = await commanded({ command: "save" });
    });

    expect(answer).toBeNull();
    expect(called("block.update")).toEqual([{ source: words }]);
    expect(bridge.onCommand).toHaveBeenCalledTimes(1);
  });
});

describe("exporting and copying an image", () => {
  const menu = () => screen.queryByRole("menu");
  const row = (name: string) => screen.getByRole("menuitem", { name });
  const press = async (on: Element, key: string) => {
    const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
    await act(async () => void on.dispatchEvent(event));
    return event;
  };
  const at = () => document.querySelector('[role="menuitem"].at')?.textContent;

  it("offers every way out where Tisty says its Export button is", async () => {
    await shown(SEQUENCE, true);

    await exporting(120);

    expect(menu()?.getAttribute("aria-label")).toBe(en.export);
    expect(screen.getAllByRole("menuitem")).toHaveLength(7);
    expect(menu()?.style.left).toBe("120px");
    expect(menu()?.style.top).toBe("0px");
  });

  it.each([
    [-30, "8px"],
    [5_000, `${window.innerWidth - 8}px`],
  ])("keeps the menu inside the window when asked at %d", async (left, placed) => {
    await shown();

    await exporting(left);

    expect(menu()?.style.left).toBe(placed);
  });

  it.each([
    ["Escape", () => press(document.body, "Escape")],
    ["Tab", () => press(document.body, "Tab")],
    ["a choice", () => click(row(en.svg))],
  ])("gives the keys back to Tisty when %s closes it", async (_, close) => {
    await shown();
    const closed = await exporting();
    expect(closed).not.toHaveBeenCalled();

    await close();

    expect(menu()).toBeNull();
    expect(closed).toHaveBeenCalledExactlyOnceWith({ back: true });
  });

  it("keeps one menu when asked again with the first still open", async () => {
    await shown();
    const first = await exporting(40);
    const second = await exporting(40);

    expect(document.querySelectorAll('[role="menu"]')).toHaveLength(1);
    expect(first).toHaveBeenCalledExactlyOnceWith({ back: false });
    expect(second).not.toHaveBeenCalled();
  });

  it.each([
    ["a press outside", () => act(async () => void fireEvent.pointerDown(text()))],
    ["the window losing the keys", () => act(async () => void fireEvent.blur(window))],
  ])("leaves the keys where they are when %s closes it", async (_, close) => {
    await shown();
    const closed = await exporting();

    await close();

    expect(menu()).toBeNull();
    expect(closed).toHaveBeenCalledExactlyOnceWith({ back: false });
  });

  it("is walked with arrows and chosen with Enter heard anywhere in the page", async () => {
    await shown();
    await exporting();
    await act(async () => (document.activeElement as HTMLElement).blur());

    const down = await press(document.body, "ArrowDown");
    expect(down.defaultPrevented).toBe(true);
    expect(at()).toBe(en.pngLight);
    await press(document.body, "End");
    expect(at()).toBe(en.copyImage);
    await press(document.body, "Home");
    expect(at()).toBe(en.pngClear);
    await act(async () => (document.activeElement as HTMLElement).blur());
    await press(document.body, "Enter");

    expect(menu()).toBeNull();
    await vi.waitFor(() => expect(called("ui.save")).toHaveLength(1));
    expect(called("ui.save")[0]).toMatchObject({ kind: "png" });
  });

  it("hears no more keys once it is gone", async () => {
    await shown();
    await exporting();
    await press(document.body, "Escape");

    const down = await press(document.body, "ArrowDown");

    expect(down.defaultPrevented).toBe(false);
  });

  it("saves a file with no name of its own, and leaves saying so to Tisty", async () => {
    await shown();
    bridge.call.mockResolvedValue({ answer: "done" });
    await exporting();

    await click(row(en.svg));

    expect(called("ui.save")).toEqual([{ kind: "svg", text: expect.stringContaining("<svg") }]);
    expect(document.body.textContent).not.toContain(en.exported);
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says an export failed only while the text is the one it was of", async () => {
    await shown();
    bridge.call.mockImplementation((method: string) =>
      method === "ui.save" ? Promise.reject(new bridge.Refused("failed")) : Promise.resolve(null),
    );
    await exporting();

    await click(row(en.svg));
    expect(screen.getByRole("alert").textContent).toBe(en.notExported);

    await typed(`${SEQUENCE}  B->>A: adios\n`);
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("copies the picture for the theme it is in, and leaves saying so to Tisty", async () => {
    await shown(SEQUENCE, true);
    await exporting();

    await click(row(en.copyImage));

    const [asked] = called("ui.copy");
    expect(Object.keys(asked)).toEqual(["png"]);
    expect(asked.png).toContain("<svg");
    expect(document.body.textContent).not.toContain(en.copiedImage);
  });

  it("exports the text as it stands when asked, not as the window opened", async () => {
    await shown();
    drawn.drawing.mockClear();
    const words = `${SEQUENCE}  B->>A: adios\n`;
    await typed(words);

    await exporting();

    await vi.waitFor(() =>
      expect(drawn.drawing.mock.calls.some((one) => JSON.stringify(one).includes("adios"))).toBe(
        true,
      ),
    );
  });

  it("copies what the studio asks to copy as the words it is, and nothing else", async () => {
    await shown(
      "erDiagram\n  cliente {\n    int id PK\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n",
    );

    await click(await screen.findByRole("button", { name: "Copy as SQL" }));

    const [asked] = called("ui.copy");
    expect(Object.keys(asked)).toEqual(["text"]);
    expect(asked.text).toMatch(/CREATE TABLE/i);
  });
});

describe("a save that failed", () => {
  const ONE = `${SEQUENCE}  B->>A: one\n`;
  const TWO = `${SEQUENCE}  B->>A: two\n`;
  const notSaved = () => screen.queryByText(en.notSaved);
  const pendingOf = (...methods: string[]) =>
    bridge.call.mockImplementation((method: string) =>
      methods.includes(method)
        ? new Promise((done, fail) => held.push({ done, fail }))
        : Promise.resolve(null),
    );
  const fail = (index: number, code = "failed") =>
    act(async () => held[index].fail(new bridge.Refused(code)));

  it.each([
    ["the write", false, "block.update"],
    ["the proposal", true, "block.propose"],
  ])(
    "says %s failed though the person went on writing, until saving again",
    async (_, asks, method) => {
      pendingOf(method);
      await shown(SEQUENCE, false, asks);
      await typed(ONE);
      await save();
      await typed(TWO);

      await fail(0);
      expect(notSaved()).not.toBeNull();
      await typed(ONE);
      expect(notSaved()).not.toBeNull();

      await save();
      expect(notSaved()).toBeNull();
    },
  );

  it("says the document could not be read again though the person went on writing", async () => {
    pendingOf("block.update", "block.get");
    await shown();
    await typed(ONE);
    await save();
    await typed(TWO);
    await fail(0, "changed");

    await fail(1);

    expect(notSaved()).not.toBeNull();
  });

  it("is said no more once the person takes the document's words", async () => {
    pendingOf("block.update", "block.get");
    await shown();
    await typed(ONE);
    await save();
    await fail(0, "changed");
    await act(async () => held[1].done({ source: `${SEQUENCE}  B->>A: theirs\n` }));
    await click(screen.getByRole("button", { name: en.keepMine }));
    await typed(TWO);
    await fail(2);
    expect(notSaved()).not.toBeNull();

    await click(screen.getByRole("button", { name: en.takeTheirs }));

    expect(notSaved()).toBeNull();
  });
});

describe("what Tisty was too busy to take", () => {
  const sent = () => called("ui.setItems") as { items: Item[] }[];
  const later = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
  const refusing = (code: string) =>
    bridge.call.mockImplementation((method: string) =>
      method === "ui.setItems" ? Promise.reject(new bridge.Refused(code)) : Promise.resolve(null),
    );

  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("is told again a second later, and no sooner", async () => {
    refusing("busy");
    await shown();

    await later(999);
    expect(sent()).toHaveLength(1);
    await later(1);

    expect(sent()).toHaveLength(2);
    expect(sent()[1]).toEqual(sent()[0]);
  });

  it("is not told again when refused for another reason", async () => {
    refusing("unknown");
    await shown();

    await later(5_000);

    expect(sent()).toHaveLength(1);
  });

  it("gives way to newer news, which alone is told again", async () => {
    refusing("busy");
    await shown();
    await typed(`${SEQUENCE}  B->>A: adios\n`);
    expect(sent()).toHaveLength(2);

    await later(1_000);

    expect(sent()).toHaveLength(3);
    expect(sent()[2]).toEqual(sent()[1]);
    expect(sent()[2]).not.toEqual(sent()[0]);
  });

  it("is told no more once the window goes", async () => {
    refusing("busy");
    await shown();
    await later(1_000);
    expect(sent()).toHaveLength(2);

    await act(async () => root?.unmount());
    root = undefined;
    await later(5_000);

    expect(sent()).toHaveLength(2);
  });
});

describe("an export that failed", () => {
  it("is said no more once the person exports again", async () => {
    bridge.call.mockImplementation((method: string) =>
      method === "ui.save" ? Promise.reject(new bridge.Refused("failed")) : Promise.resolve(null),
    );
    await shown();
    await exporting();
    await click(screen.getByRole("menuitem", { name: en.svg }));
    expect(screen.getByRole("alert").textContent).toBe(en.notExported);

    await exporting();

    expect(screen.queryByRole("alert")).toBeNull();
  });
});
