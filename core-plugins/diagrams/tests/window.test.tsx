import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { fireEvent, screen } from "@testing-library/dom";
import type { Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import en from "../src/words/own.en.json";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  call: vi.fn(),
  onLook: vi.fn(),
  onDecided: vi.fn(),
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

import { kindName, kindOf } from "../src/studio/read";
import { dictionaryOf, sayIn } from "../src/studio/words";
import { DiagramWindow } from "../src/window";

const say = sayIn(dictionaryOf("en"));
const named = (source: string) => kindName(kindOf(source), "en");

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
let decided: ((said: { accepted: boolean; source: string }) => void) | undefined;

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
    ...Object.values(drawn),
  ])
    one.mockReset();
  bridge.onDecided.mockImplementation((hear: typeof decided) => {
    decided = hear;
  });
  bridge.call.mockResolvedValue(null);
  drawn.drawing.mockResolvedValue(SVG);
});

let root: Root | undefined;

afterEach(async () => {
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
const state = () => document.querySelector("header output")?.textContent;
const saveButton = () => screen.getByRole<HTMLButtonElement>("button", { name: en.save });
const typed = (words: string) =>
  act(async () => void fireEvent.change(text(), { target: { value: words } }));
const pressed = async (init: KeyboardEventInit) => {
  const event = new KeyboardEvent("keydown", { cancelable: true, bubbles: true, ...init });
  await act(async () => void window.dispatchEvent(event));
  return event;
};

describe("the window's words about what is written", () => {
  it("says it is saved, with nothing to save and the kind of diagram it holds", async () => {
    await shown();

    expect(state()).toBe(en.saved);
    expect(saveButton().disabled).toBe(true);
    expect(text().value).toBe(SEQUENCE);
    expect(document.querySelector("header")?.textContent).toContain(named(SEQUENCE));
    expect(called("block.hold")).toEqual([{ source: null }]);
  });

  it("says it is not saved yet once the text changes, and holds the text until it matches", async () => {
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;

    await typed(words);
    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
    await vi.waitFor(() =>
      expect(called("block.hold")).toEqual([{ source: null }, { source: words }]),
    );

    await typed(SEQUENCE);
    expect(state()).toBe(en.saved);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
    expect(called("block.hold")).toHaveLength(3);
  });

  it("reads the text as Rust writes it back, so a closing line break is not a change", async () => {
    await shown("sequenceDiagram\n  A->>B: hola");

    await typed("sequenceDiagram\n  A->>B: hola\n");

    expect(state()).toBe(en.saved);
    expect(called("block.hold")).toEqual([{ source: null }]);
  });

  it("names the kind it holds as the text goes from one to another", async () => {
    await shown(FLOW);
    expect(document.querySelector("header")?.textContent).toContain(named(FLOW));

    await typed(SEQUENCE);

    expect(document.querySelector("header")?.textContent).not.toContain(named(FLOW));
  });
});

describe("saving", () => {
  it("writes the text once, says it is saving meanwhile and is saved after", async () => {
    holding();
    await shown();
    const words = `${SEQUENCE}  B->>A: adios\n`;
    await typed(words);

    await click(saveButton());
    await click(saveButton());
    expect(called("block.update")).toEqual([{ source: words }]);
    expect(state()).toBe(en.saving);
    expect(saveButton().disabled).toBe(true);

    await act(async () => held[0].done(null));

    expect(state()).toBe(en.saved);
    expect(saveButton().disabled).toBe(true);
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

    await click(saveButton());
    await act(async () => held[0].fail(new bridge.Refused("failed")));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
    expect(called("block.hold").at(-1)).toEqual({ source: words });

    await click(saveButton());
    expect(screen.queryByRole("alert")).toBeNull();
    await act(async () => held[1].done(null));

    expect(state()).toBe(en.saved);
    expect(called("block.update")).toEqual([{ source: words }, { source: words }]);
  });

  it("is saved against the text written, not the one typed while it was being written", async () => {
    holding();
    await shown();
    await typed(`${SEQUENCE}  B->>A: one\n`);

    await click(saveButton());
    await typed(`${SEQUENCE}  B->>A: two\n`);
    await act(async () => held[0].done(null));

    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
  });
});

describe("saving where Tisty asks the person first", () => {
  const MINE = `${SEQUENCE}  B->>A: mine\n`;
  const THEIRS = `${SEQUENCE}  B->>A: theirs\n`;
  const decide = (accepted: boolean, source: string) =>
    act(async () => void decided?.({ accepted, source }));
  const proposals = () => called("block.propose");

  it("proposes the text and never writes it, and stays saving until Tisty says what was decided", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);

    await click(saveButton());
    await click(saveButton());

    expect(proposals()).toEqual([{ source: MINE }]);
    expect(called("block.update")).toEqual([]);
    expect(state()).toBe(en.saving);
    expect(saveButton().disabled).toBe(true);
  });

  it("is saved once the person accepts", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await click(saveButton());

    await decide(true, MINE);

    expect(state()).toBe(en.saved);
    expect(saveButton().disabled).toBe(true);
    expect(text().value).toBe(MINE);
    await vi.waitFor(() => expect(called("block.hold").at(-1)).toEqual({ source: null }));
  });

  it("stays unsaved and can propose again once the person refuses over the same words", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await click(saveButton());

    await decide(false, SEQUENCE);

    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    await click(saveButton());
    expect(proposals()).toEqual([{ source: MINE }, { source: MINE }]);
  });

  it("offers the document's words when the refusal says other words", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await click(saveButton());

    await decide(false, THEIRS);

    expect(state()).toBe(en.unsaved);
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
    await click(saveButton());
    await decide(false, THEIRS);

    await click(screen.getByRole("button", { name: en.takeTheirs }));

    expect(text().value).toBe(THEIRS);
    expect(state()).toBe(en.saved);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    expect(proposals()).toHaveLength(1);
  });

  it("proposes its own again when asked to save mine over it, and is saved once accepted", async () => {
    await shown(SEQUENCE, false, true);
    await typed(MINE);
    await click(saveButton());
    await decide(false, THEIRS);

    await click(screen.getByRole("button", { name: en.keepMine }));

    expect(proposals()).toEqual([{ source: MINE }, { source: MINE }]);
    expect(called("block.update")).toEqual([]);
    expect(state()).toBe(en.saving);
    await decide(true, MINE);
    expect(state()).toBe(en.saved);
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

    await click(saveButton());

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
  });

  it("goes on as before without asks, writing and never proposing", async () => {
    await shown(SEQUENCE, false, false);
    await typed(MINE);

    await click(saveButton());

    expect(called("block.update")).toEqual([{ source: MINE }]);
    expect(proposals()).toEqual([]);
    expect(state()).toBe(en.saved);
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
    await click(saveButton());
    await moved();
  };

  it("asks what the document says, shows the notice and offers both", async () => {
    await asked();

    expect(screen.getByRole("alert").textContent).toBe(en.moved);
    expect(takeTheirs().disabled).toBe(false);
    expect(keepMine().disabled).toBe(false);
    expect(called("block.get")).toEqual([{}]);
    expect(writes()).toEqual([{ source: MINE }]);
    expect(state()).toBe(en.unsaved);
    expect(text().value).toBe(MINE);
    expect(screen.queryByText(en.notSaved)).toBeNull();
    expect(called("block.hold").at(-1)).toEqual({ source: MINE });
  });

  it("sends nothing from Save or Control and S until the person picks", async () => {
    await asked();

    expect(saveButton().disabled).toBe(true);
    await click(saveButton());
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
    expect(state()).toBe(en.saved);
    expect(saveButton().disabled).toBe(true);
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

    await click(saveButton());
    await act(async () => held[1].done(null));

    expect(writes()).toEqual([{ source: MINE }, { source: words }]);
    expect(state()).toBe(en.saved);
  });

  it("sends its own text again when asked to keep mine, and is saved", async () => {
    await asked();

    await click(keepMine());
    expect(writes()).toEqual([{ source: MINE }, { source: MINE }]);
    expect(state()).toBe(en.saving);
    expect(keepMine().disabled).toBe(true);
    expect(takeTheirs().disabled).toBe(true);
    await act(async () => held[1].done(null));

    expect(state()).toBe(en.saved);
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
    expect(state()).toBe(en.unsaved);
    expect(called("block.get")).toHaveLength(2);
    await click(takeTheirs());
    expect(text().value).toBe(LATER);
    expect(state()).toBe(en.saved);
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
    await click(saveButton());

    await moved();

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByText(en.moved)).toBeNull();
    expect(state()).toBe(en.unsaved);
    expect(saveButton().disabled).toBe(false);
  });

  it("says it could not be saved, and offers nothing, for another refusal", async () => {
    refusing();
    await shown();
    await typed(MINE);
    await click(saveButton());

    await act(async () => held[0].fail(new bridge.Refused("busy")));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
    expect(called("block.get")).toEqual([]);
  });

  it("does not take a refusal that is not Tisty's for the document having changed", async () => {
    refusing();
    await shown();
    await typed(MINE);
    await click(saveButton());

    await act(async () => held[0].fail(Object.assign(new Error("changed"), { code: "changed" })));

    expect(screen.getByRole("alert").textContent).toBe(en.notSaved);
    expect(screen.queryByRole("button", { name: en.keepMine })).toBeNull();
  });
});

describe("exporting and copying an image", () => {
  const menu = () => screen.queryByRole("menu");
  const row = (name: string) => screen.getByRole("menuitem", { name });

  it("offers every way out under Export, in the look the window has", async () => {
    await shown(SEQUENCE, true);

    await click(screen.getByRole("button", { name: `${en.export} ▾` }));

    expect(menu()?.getAttribute("aria-label")).toBe(en.export);
    expect(screen.getAllByRole("menuitem")).toHaveLength(7);
  });

  it("saves a file with no name of its own, says so, and stops saying so when the text changes", async () => {
    await shown();
    bridge.call.mockResolvedValue({ answer: "done" });
    await click(screen.getByRole("button", { name: `${en.export} ▾` }));

    await click(row(en.svg));

    expect(called("ui.save")).toEqual([{ kind: "svg", text: expect.stringContaining("<svg") }]);
    expect(screen.getByText(en.exported)).toBeTruthy();

    await typed(`${SEQUENCE}  B->>A: adios\n`);
    expect(screen.queryByText(en.exported)).toBeNull();
  });

  it("copies the picture for the theme it is in, and says it was copied", async () => {
    await shown(SEQUENCE, true);
    await click(screen.getByRole("button", { name: `${en.export} ▾` }));

    await click(row(en.copyImage));

    const [asked] = called("ui.copy");
    expect(asked.kind).toBe("png");
    expect(asked.text).toContain("<svg");
    expect(screen.getByText(en.copiedImage)).toBeTruthy();
  });

  it("copies what the studio asks to copy as the words it is, and nothing else", async () => {
    await shown(
      "erDiagram\n  cliente {\n    int id PK\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n",
    );

    await click(await screen.findByRole("button", { name: "Copy as SQL" }));

    const [asked] = called("ui.copy");
    expect(Object.keys(asked)).toEqual(["kind", "text"]);
    expect(asked.kind).toBe("text");
    expect(asked.text).toMatch(/CREATE TABLE/i);
  });
});
