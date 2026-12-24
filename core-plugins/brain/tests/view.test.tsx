import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Group } from "../src/brainsty";
import { keep, recalled } from "../src/keeping";
import { adopt, fill, t } from "../src/locales";
import Brainsty, { AGENTS, SPIN, TRAVEL } from "../src/ui/Brainsty";
import BrainstyView from "../src/ui/BrainstyView";
import Corner from "../src/ui/brainsty/Corner";
import { LEGEND } from "../src/ui/brainsty/Legend";
import { card as blank } from "./card";
import { groupOf, networkOf, neuronOf } from "./shapes";

type Step = { x: Float32Array; y: Float32Array; done: boolean; iterations: number; ms: number };

type Hands = { pick: (node: number) => void; open: (node: number) => void; clear: () => void };

const bridge = vi.hoisted(() => ({ call: vi.fn(), copy: vi.fn(), ask: vi.fn(), open: vi.fn() }));
vi.mock("../src/bridge", () => bridge);

const sigma = vi.hoisted(() => ({
  zoom: 0.5,
  turns: [] as unknown[],
  placed: 0,
  rethemed: 0,
  killed: 0,
  stopped: 0,
  focused: [] as number[],
  lit: [] as (number[] | null)[],
  hidden: [] as boolean[][],
  saidAsDrawn: "" as string | null,
  hands: null as Hands | null,
  step: null as ((step: Step) => void) | null,
}));

vi.mock("../src/ui/brainsty/drawing", () => ({
  drawNetwork: () => {
    sigma.saidAsDrawn = document.body.textContent;
    return drawing;
  },
}));

const drawing = vi.hoisted(() => ({
  place: () => sigma.placed++,
  retheme: () => sigma.rethemed++,
  zoom: () => sigma.zoom,
  toScreen: (point: [number, number]) => point,
  toGraph: (point: [number, number]) => point,
  nodeOnScreen: () => undefined,
  onFrame: () => () => {},
  beforeFrame: () => () => {},
  light: (nodes: ReadonlySet<number> | null) => sigma.lit.push(nodes ? [...nodes] : null),
  hide: (hidden: boolean[]) => sigma.hidden.push(hidden),
  beside: (node: number) => (node === 0 ? [1] : []),
  heed: (hands: Hands) => {
    sigma.hands = hands;
    return () => {
      sigma.hands = null;
    };
  },
  focus: (node: number) => sigma.focused.push(node),
  turn: (turn: unknown) => sigma.turns.push(turn),
  turned: () => false,
  kill: () => sigma.killed++,
}));

vi.mock("../src/ui/brainsty/layingOut", () => ({
  layOut: (_: unknown, onStep: (step: Step) => void) => {
    sigma.step = onStep;
    return () => sigma.stopped++;
  },
}));

const PROJECTS = groupOf({ id: "f1", name: "Proyectos", color: "teal" });

const small = networkOf({
  nodes: [
    { id: "notes.md", kind: "doc", title: "Notes", group: "f1", state: "open" },
    { id: "01A", kind: "task", title: "buy bread", state: "open" },
    { id: "#home", kind: "tag", title: "home" },
  ],
  edges: [
    [0, 1, 0],
    [1, 2, 3],
  ],
  near: 1,
  groups: [PROJECTS],
});

const guessing = networkOf({
  ...small,
  nodes: [
    ...small.nodes,
    { id: "plans.md", kind: "doc", title: "Plans", state: "open" },
    { id: "01B", kind: "task", title: "buy milk", state: "open" },
  ],
  guessed: [
    { from: 1, to: 4, score: 0.6, shared: ["buy", "groceries"] },
    { from: 3, to: 1, score: 0.9, shared: ["plans", "bread"] },
    { from: 3, to: 4, score: 0.5, shared: ["bread"] },
  ],
});

const MAP = "attachments/map-1a2b3c4d.png";

const filed = networkOf({
  ...small,
  nodes: [...small.nodes, { id: MAP, kind: "file", title: "map-1a2b3c4d.png" }],
  edges: [...small.edges, [0, 3, 4]],
});

const tisty = {
  network: (): Promise<unknown> => Promise.resolve(small),
  card: null as unknown,
  file: null as unknown,
};

const asked = (method: string) =>
  bridge.call.mock.calls.filter(([one]) => one === method).map(([, args]) => args);

let root: Root | null = null;
let into: HTMLElement;

const mount = async (element: React.ReactNode) => {
  into = document.createElement("div");
  document.body.append(into);
  const made = createRoot(into);
  root = made;
  await act(async () => made.render(element));
};

const unmount = async () => {
  const made = root;
  root = null;
  if (made) await act(async () => made.unmount());
  into?.remove();
};

const until = (check: () => void) =>
  vi.waitFor(async () => {
    await act(async () => {});
    check();
  });

const named = (selector: string, name: string, scope: ParentNode = into) =>
  [...scope.querySelectorAll<HTMLElement>(selector)].find(
    (one) => (one.getAttribute("aria-label") ?? one.textContent) === name,
  );

const need = <T,>(one: T | null | undefined): T => {
  if (!one) throw new Error("not on screen");
  return one;
};

const button = (name: string, scope?: ParentNode) => need(named("button", name, scope));
const card = (title: string) => named("aside", title);
const region = (name: string, scope?: ParentNode) => named("section", name, scope);
const searchbox = () => need(into.querySelector<HTMLInputElement>('input[type="search"]'));
const figure = () => need(into.querySelector("figure"));
const shows = (text: string) => expect(document.body.textContent).toContain(text);

const click = (one: HTMLElement) => act(async () => one.click());

const enter = (field: HTMLInputElement | HTMLSelectElement, value: string) =>
  act(async () => {
    const set = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(field), "value")?.set;
    set?.call(field, value);
    const kind = field instanceof HTMLSelectElement ? "change" : "input";
    field.dispatchEvent(new Event(kind, { bubbles: true }));
  });

const press = (key: string, held: KeyboardEventInit = {}, target?: Element | null) =>
  act(async () => {
    (target ?? document.activeElement ?? document.body).dispatchEvent(
      new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...held }),
    );
  });

const type = async (value: string) => {
  await act(async () => searchbox().focus());
  await enter(searchbox(), value);
};

const pick = (node: number) => act(async () => sigma.hands?.pick(node));

const onLeave = vi.fn();
const onOpen = vi.fn();

const drawn = async (near = "01A") => {
  await mount(<BrainstyView near={near} onOpen={onOpen} onLeave={onLeave} />);
  await until(() => expect(sigma.hands).not.toBeNull());
};

const laid = (done = true) =>
  act(async () =>
    sigma.step?.({
      x: new Float32Array(3),
      y: new Float32Array(3),
      done,
      iterations: done ? 20 : 10,
      ms: done ? 12.4 : 5,
    }),
  );

const frames = () =>
  act(async () => {
    for (let n = 0; n < 5; n++) await new Promise((frame) => requestAnimationFrame(frame));
  });

beforeEach(() => {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  adopt("en");
  bridge.call.mockReset();
  bridge.ask.mockReset();
  bridge.copy.mockReset();
  bridge.open.mockReset();
  bridge.ask.mockResolvedValue(undefined);
  bridge.copy.mockResolvedValue(undefined);
  bridge.open.mockResolvedValue(undefined);
  bridge.call.mockImplementation((method: string) => {
    if (method === "links.getNetwork") return tisty.network();
    if (method === "links.getCard") return Promise.resolve(tisty.card);
    if (method === "links.getFile") return Promise.resolve(tisty.file);
    if (method === "links.getPreview")
      return Promise.resolve({ image: "data:image/png;base64,map" });
    return Promise.resolve(null);
  });
  for (const key of [TRAVEL, SPIN, AGENTS, LEGEND]) keep(key, null);
  bridge.call.mockClear();
  onLeave.mockReset();
  onOpen.mockReset();
  tisty.network = () => Promise.resolve(small);
  tisty.file = null;
  tisty.card = {
    ...blank,
    id: "notes.md",
    kind: "doc",
    title: "Notes",
    state: "open",
    address: "tisty://doc/notes",
    bytes: 2400,
    words: 380,
    changedAt: "2026-11-18T15:00:00Z",
    createdAt: "2026-11-02T15:00:00Z",
    language: "en",
    pageOf: { id: "plans.md", kind: "doc", title: "Plans" },
    tags: ["home"],
    citedBy: [{ id: "01A", kind: "task", title: "buy bread" }],
  };
  Object.assign(sigma, {
    zoom: 0.5,
    turns: [],
    placed: 0,
    rethemed: 0,
    killed: 0,
    stopped: 0,
    focused: [],
    lit: [],
    hidden: [],
    hands: null,
    step: null,
  });
});

afterEach(async () => {
  await unmount();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

describe("the view in the panel", () => {
  it("asks for the network near what it was opened on, counts it and leaves with Escape", async () => {
    await drawn();

    shows(fill("brainstyCounted", "3", "2"));
    expect(asked("links.getNetwork")).toEqual([{ near: "01A" }]);
    await press("Escape");
    expect(onLeave).toHaveBeenCalledTimes(1);
  });

  it("asks for what was last touched when nothing is open beside it", async () => {
    await mount(<BrainstyView onOpen={onOpen} onLeave={onLeave} />);

    await until(() => expect(asked("links.getNetwork")).toEqual([{}]));
  });

  it("says it is reading until Tisty answers, then that the base is still being built", async () => {
    let answer: (value: unknown) => void = () => {};
    tisty.network = () =>
      new Promise((done) => {
        answer = done;
      });
    await mount(<BrainstyView />);
    shows(t("brainstyReading"));
    await until(() => expect(asked("links.getNetwork")).toHaveLength(1));

    await act(async () => answer(null));

    await until(() => shows(t("brainstyNotYet")));
  });

  it("keeps saying it is reading until the network is drawn", async () => {
    await drawn();

    expect(sigma.saidAsDrawn).toContain(t("brainstyReading"));
    expect(document.body.textContent).not.toContain(t("brainstyReading"));
  });

  it("says there is nothing to draw when nothing is in sight", async () => {
    tisty.network = () => Promise.resolve(networkOf({ nodes: [] }));
    await mount(<BrainstyView />);

    await until(() => shows(t("brainstyEmpty")));
    expect(into.querySelector("figure")).toBeNull();
  });

  it("tells what the cap left out", async () => {
    tisty.network = () => Promise.resolve({ ...small, leftOut: { nodes: 1200, edges: 34 } });
    await drawn();

    const out = fill("brainstyLeftOut", "1,200", "34");
    shows(out);
    expect(into.querySelector(`[title="${t("brainstyLeftOutWhy")}"]`)?.textContent).toBe(out);
  });

  it("alerts when the network could not be read, instead of drawing it", async () => {
    tisty.network = () => Promise.reject(new Error("refused"));
    await mount(<BrainstyView />);

    await until(() =>
      expect(into.querySelector('[role="alert"]')?.textContent?.trim()).toBeTruthy(),
    );
    expect(into.querySelector("figure")).toBeNull();
  });

  it("leaves Escape to what sits over it and to a field elsewhere in the window", async () => {
    await drawn();
    const elsewhere = document.createElement("input");
    document.body.append(elsewhere);
    const shut = (e: Event) => e.preventDefault();

    await press("Escape", {}, elsewhere);
    document.body.addEventListener("keydown", shut);
    await press("Escape", {}, document.body);
    document.body.removeEventListener("keydown", shut);

    expect(onLeave).not.toHaveBeenCalled();
  });

  it("asks Tisty to take the person back on Escape when no one else said how", async () => {
    await mount(<BrainstyView />);
    await until(() => expect(sigma.hands).not.toBeNull());

    await press("Escape", {}, document.body);

    expect(bridge.ask).toHaveBeenCalledWith("ui.leave", {});
  });

  it("asks Tisty to open a document, a task or a tag, and leaves a file where it is", async () => {
    tisty.network = () => Promise.resolve(filed);
    await mount(<BrainstyView />);
    await until(() => expect(sigma.hands).not.toBeNull());

    for (const node of [0, 1, 2, 3]) await act(async () => sigma.hands?.open(node));

    expect(bridge.ask.mock.calls).toEqual([
      ["ui.open", { kind: "doc", id: "notes.md" }],
      ["ui.open", { kind: "task", id: "01A" }],
      ["ui.open", { kind: "tag", id: "home" }],
    ]);
  });

  it("redraws once when the panel changes width while the window does not", async () => {
    const watched: { told?: () => void; gone: boolean } = { gone: false };
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(told: () => void) {
          watched.told = told;
        }
        observe() {}
        disconnect() {
          watched.gone = true;
        }
      },
    );
    const resized = vi.fn();
    window.addEventListener("resize", resized);
    await drawn();

    watched.told?.();
    watched.told?.();
    await frames();
    await unmount();
    window.removeEventListener("resize", resized);

    expect(resized).toHaveBeenCalledTimes(1);
    expect(watched.gone).toBe(true);
  });
});

describe("the network once drawn", () => {
  it("takes the focus, follows the layout as it settles and says how long it took", async () => {
    await drawn();
    await until(() => expect(document.activeElement).toBe(figure()));

    await laid(false);
    await laid();

    expect(sigma.placed).toBe(2);
    expect(sigma.focused).toEqual([]);
    expect(figure().dataset.laidMs).toBe("12");
    expect(figure().dataset.iterations).toBe("20");
    expect(figure().dataset.drawnMs).toMatch(/^\d+$/);
    expect(performance.getEntriesByName("brainsty-opened")).toHaveLength(0);
  });

  it("takes a new theme and lets go of the drawing and the layout once gone", async () => {
    await drawn();

    document.documentElement.setAttribute("data-theme", "dark");
    await until(() => expect(sigma.rethemed).toBe(1));
    document.documentElement.removeAttribute("data-theme");
    await unmount();

    expect(sigma.killed).toBe(1);
    expect(sigma.stopped).toBe(1);
  });

  it("takes a folder's new colour without laying the network out again", async () => {
    const view = (groups: Group[]) => (
      <Brainsty network={small} groups={groups} onOpen={onOpen} escaping={{ current: null }} />
    );
    await mount(view([PROJECTS]));

    await act(async () => root?.render(view([{ ...PROJECTS }])));
    expect(sigma.rethemed).toBe(0);
    await act(async () => root?.render(view([{ ...PROJECTS, color: "amber" }])));

    expect(sigma.rethemed).toBe(1);
    expect(sigma.killed).toBe(0);
    expect(sigma.stopped).toBe(0);
  });
});

describe("the card of a picked node", () => {
  it("tells a document's folder, facts, tags and who points at it, and opens it", async () => {
    await drawn();

    await pick(0);
    await until(() => shows(t("brainstyFactWrote")));

    const preview = need(card("Notes"));
    expect(preview.textContent).toContain("Proyectos");
    expect(preview.textContent).toContain(fill("brainstyTies", "1"));
    expect(preview.textContent).toContain(fill("brainstyFactWords", "2.4 kB", "380"));
    expect(preview.textContent).toContain(t("brainstyFactMade"));
    expect(preview.textContent).toContain("EN");
    expect(preview.textContent).toContain("#home");
    expect(preview.textContent).toContain("Plans");
    expect(preview.textContent).toContain("tisty://doc/notes");
    expect(region(t("brainstyTiesTitle"), preview)?.textContent).toContain(t("brainstyTies_cite"));
    expect(asked("links.getCard")).toEqual([{ id: "notes.md" }]);
    expect(sigma.lit.at(-1)).toEqual([0, 1]);

    await click(button(t("copyLink"), preview));
    expect(bridge.copy).toHaveBeenCalledWith({ doc: "notes.md" });
    await click(button(t("brainstyOpen"), preview));
    expect(onOpen).toHaveBeenCalledWith(small.nodes[0]);

    await click(button("buy bread", preview));
    expect(card("buy bread")).toBeTruthy();
    expect(sigma.focused).toEqual([1]);
  });

  it("shuts with its button, and on a click on nothing", async () => {
    await drawn();

    await pick(0);
    await click(button(t("brainstyClosePreview")));
    expect(card("Notes")).toBeUndefined();
    await pick(0);
    await act(async () => sigma.hands?.clear());

    expect(card("Notes")).toBeUndefined();
    expect(sigma.lit.at(-1)).toBeNull();
  });

  it("says what a link is for on a press", async () => {
    await drawn();
    await pick(0);
    await until(() => expect(named("button", t("brainstyLinkAsk"))).toBeTruthy());
    const ask = button(t("brainstyLinkAsk"));
    expect(ask.getAttribute("aria-expanded")).toBe("false");

    await click(ask);

    expect(ask.getAttribute("aria-expanded")).toBe("true");
    shows(t("brainstyLinkWhat"));
  });

  it("tells a task's state, days, steps and family, and nothing it does not know", async () => {
    tisty.card = {
      ...blank,
      id: "01A",
      kind: "task",
      title: "buy bread",
      state: "open",
      standing: "late",
      address: "tisty://task?id=01A",
      day: "2026-11-18",
      deadline: "2026-11-20",
      steps: { done: 2, total: 5, saidDone: 1 },
      source: "sereno#12",
      partOf: { id: "01Z", kind: "task", title: "the party" },
      parts: [{ id: "01Y", kind: "task", title: "the cake" }],
    };
    await drawn();

    await pick(1);
    await until(() => shows(t("brainstyFactState")));

    const facts = Object.fromEntries(
      [...need(card("buy bread")).querySelectorAll("dt")].map((one) => [
        one.textContent,
        one.nextElementSibling?.textContent,
      ]),
    );
    expect(facts[t("brainstyFactState")]).toBe(
      `${t("brainstyStanding_live")} · ${t("brainstyDue_late")}`,
    );
    expect(facts[t("brainstyFactDate")]).toMatch(/18/);
    expect(facts[t("brainstyFactDeadline")]).toMatch(/20/);
    expect(facts[t("brainstyFactSteps")]).toContain(fill("brainstyFactStepsDone", "2", "5"));
    expect(facts[t("brainstyFactSteps")]).toContain(fill("stepsWaiting", "1"));
    expect(facts[t("brainstyFactSource")]).toBe("sereno#12");
    expect(facts[t("brainstyFactPartOf")]).toBe("the party");
    expect(facts[t("brainstyFactParts")]).toBe("1");
    expect(facts[t("brainstyFactSize")]).toBeUndefined();
    expect(region(t("brainstyPointedHere"))).toBeUndefined();
    await click(button(t("copyLink")));
    expect(bridge.copy).toHaveBeenCalledWith({ task: "01A" });
  });

  it("lists six of those that point here and counts the rest, linking only those in the network", async () => {
    tisty.card = {
      ...blank,
      citedBy: [{ id: "01A", kind: "task", title: "buy bread" }],
      mentionedBy: [
        { id: "#gone", kind: "tag", title: "gone" },
        ...Array.from({ length: 6 }, (_, n) => ({ id: `x${n}`, kind: "doc", title: `Far ${n}` })),
      ],
    };
    await drawn();

    await pick(0);
    await until(() => shows(t("brainstyPointedHere")));

    const pointing = need(region(t("brainstyPointedHere")));
    expect([...pointing.querySelectorAll("li")].map((one) => one.textContent)).toEqual([
      "buy bread",
      "#gone",
      "Far 0",
      "Far 1",
      "Far 2",
      "Far 3",
      fill("brainstyLegendMore", "2"),
    ]);
    expect([...pointing.querySelectorAll("button")].map((one) => one.textContent)).toEqual([
      "buy bread",
    ]);
  });

  it("asks no card for a tag, and shows no link for it", async () => {
    await drawn();

    await pick(2);

    expect(need(card("home")).querySelector("h2")?.textContent).toBe("#home");
    expect(asked("links.getCard")).toEqual([]);
    expect(region(t("brainstyFactLink"))).toBeUndefined();
  });

  it("shows a file's picture, kind and size, who uses it, and opens it or its folder", async () => {
    tisty.network = () => Promise.resolve(filed);
    tisty.file = { bytes: 2400, changedAt: "2026-11-18T15:00:00Z" };
    await drawn();

    await pick(3);
    await until(() =>
      expect(into.querySelector("aside img")?.getAttribute("src")).toBe(
        "data:image/png;base64,map",
      ),
    );

    const preview = need(card("map-1a2b3c4d.png"));
    expect(preview.textContent).toContain(`${t("kindImage")} · PNG`);
    expect(preview.textContent).toContain("2.4 kB");
    expect(preview.textContent).toContain(t("brainstyFactChanged"));
    expect(region(t("brainstyTiesTitle"), preview)).toBeUndefined();
    expect(asked("links.getFile")).toEqual([{ id: MAP }]);

    await click(button(t("brainstyOpen"), preview));
    await click(button(t("brainstyShowInFolder"), preview));
    expect(bridge.open.mock.calls).toEqual([
      [{ kind: "file", id: MAP }],
      [{ kind: "file", id: MAP, inFolder: true }],
    ]);
    expect(onOpen).not.toHaveBeenCalled();
    expect(preview.querySelector('[role="alert"]')).toBeNull();

    for (const word of ["brainstyOpen", "brainstyShowInFolder"] as const) {
      bridge.open.mockRejectedValueOnce(new Error("timeout"));
      await click(button(t(word), preview));
      expect(preview.querySelector('[role="alert"]')?.textContent).toBe(t("brainstyFailed"));
    }

    await click(button("Notes", need(region(t("brainstyUsedIn"), preview))));
    expect(card("Notes")).toBeTruthy();
  });

  it("says no more than the name of a file Tisty will tell nothing about", async () => {
    tisty.network = () => Promise.resolve(filed);
    await drawn();

    await pick(3);
    await until(() => expect(asked("links.getFile")).toHaveLength(1));

    const preview = need(card("map-1a2b3c4d.png"));
    expect(preview.querySelector("dl")).toBeNull();
    expect(preview.querySelector("img")).toBeNull();
    expect(named("button", t("brainstyOpen"), preview)).toBeUndefined();
    expect(asked("links.getPreview")).toEqual([]);
  });

  it("lists what Tisty guesses beside it, strongest first, with why, until the filter takes them", async () => {
    tisty.network = () => Promise.resolve(guessing);
    await drawn();

    await pick(1);

    const alike = need(region(t("brainstyAlike")));
    expect([...alike.querySelectorAll("button")].map((one) => one.textContent)).toEqual([
      "Plans",
      "buy milk",
    ]);
    expect([...alike.querySelectorAll("em")].map((one) => one.textContent)).toEqual([
      "plans",
      "bread",
      "buy",
      "groceries",
    ]);
    expect(sigma.lit.at(-1)).toEqual([1, 3, 4]);

    await click(button(t("brainstyFilters")));
    await click(button(t("brainstyKind_doc")));
    expect(
      [...need(region(t("brainstyAlike"))).querySelectorAll("button")].map(
        (one) => one.textContent,
      ),
    ).toEqual(["buy milk"]);
    await click(button(t("brainstyKind_doc")));
    await click(button(t("brainstyAlike"), need(into.querySelector("fieldset"))));

    expect(region(t("brainstyAlike"))).toBeUndefined();
    expect(sigma.lit.at(-1)).toEqual([1]);
    await click(button(t("brainstyEverything")));
    expect(region(t("brainstyAlike"))).toBeTruthy();
  });
});

describe("finding and filtering", () => {
  it("lists what matches and brings the chosen one close, handing the keys back", async () => {
    await drawn();

    await type("bread");
    expect(need(into.querySelector("ul")).textContent).toBe(`buy bread${t("brainstyOne_task")}`);
    await click(need(into.querySelector<HTMLElement>("ul button")));

    expect(sigma.focused).toEqual([1]);
    expect(card("buy bread")).toBeTruthy();
    expect(searchbox().value).toBe("");
    expect(document.activeElement).toBe(figure());
  });

  it("takes the first find with Enter, and opens it with a second Enter", async () => {
    await drawn();

    await type("zzz");
    shows(t("brainstyNothingFound"));
    await press("Enter");
    expect(sigma.focused).toEqual([]);
    await type("bread");
    await press("Enter");
    expect(sigma.focused).toEqual([1]);
    await press("Enter");

    expect(onOpen).toHaveBeenCalledWith(small.nodes[1]);
  });

  it("lets go of the search, then the picked node, then the view with each Escape", async () => {
    await drawn();
    await pick(1);
    await press("/", {}, figure());
    expect(document.activeElement).toBe(searchbox());
    await enter(searchbox(), "zzz");

    await press("Escape");
    expect(searchbox().value).toBe("");
    expect(document.activeElement).toBe(figure());
    expect(card("buy bread")).toBeTruthy();
    await press("Escape");
    expect(card("buy bread")).toBeUndefined();
    expect(onLeave).not.toHaveBeenCalled();
    await press("Escape");
    expect(onLeave).toHaveBeenCalledTimes(1);
  });

  it("leaves an empty search with Escape before anything else", async () => {
    await drawn();
    await pick(0);
    await press("/", {}, figure());

    await press("Escape");

    expect(document.activeElement).toBe(figure());
    expect(card("Notes")).toBeTruthy();
    expect(onLeave).not.toHaveBeenCalled();
  });

  it("hides by kind and tag, drops a card that got hidden and shows everything again", async () => {
    await drawn();
    await pick(1);
    await click(button(t("brainstyFilters")));

    await click(button(t("brainstyKind_task")));
    expect(sigma.hidden.at(-1)).toEqual([false, true, false]);
    expect(card("buy bread")).toBeUndefined();
    await enter(need(into.querySelector("select")), "2");
    expect(sigma.hidden.at(-1)).toEqual([true, true, false]);
    await enter(need(into.querySelector("select")), "");
    expect(sigma.hidden.at(-1)).toEqual([false, true, false]);
    await click(button(t("brainstyEverything")));
    expect(sigma.hidden.at(-1)).toEqual([false, false, false]);
  });

  it("hides by state and by period", async () => {
    const today = new Date().toISOString().slice(0, 10);
    tisty.network = () =>
      Promise.resolve({
        ...small,
        nodes: [
          { ...small.nodes[0], day: today },
          { ...small.nodes[1], state: "done", day: "2020-01-01" },
          small.nodes[2],
        ],
      });
    await drawn();
    await click(button(t("brainstyFilters")));

    await click(button(t("brainstyStanding_done")));
    expect(sigma.hidden.at(-1)).toEqual([false, true, false]);
    await click(button(t("brainstyStanding_done")));
    expect(sigma.hidden.at(-1)).toEqual([false, false, false]);
    await click(button(t("brainstyPeriod_7")));
    expect(sigma.hidden.at(-1)).toEqual([false, true, false]);
    await click(button(t("brainstyPeriod_0")));
    expect(sigma.hidden.at(-1)).toEqual([false, false, false]);
  });

  it("leaves the agents' files out until asked, and remembers the choice", async () => {
    tisty.network = () =>
      Promise.resolve({
        ...small,
        nodes: [
          ...small.nodes,
          neuronOf({ id: "CLAUDE.md", kind: "doc", title: "CLAUDE", group: "a1" }),
        ],
        groups: [PROJECTS, groupOf({ id: "a1", name: "AGENTS", agents: true })],
      });
    await drawn();
    expect(sigma.hidden.at(-1)).toEqual([false, false, false, true]);
    await click(button(t("brainstyFilters")));

    await click(button(t("brainstyShowAgents")));
    expect(sigma.hidden.at(-1)).toEqual([false, false, false, false]);
    expect(bridge.call).toHaveBeenCalledWith("store.set", { key: AGENTS, value: "shown" });
    await unmount();
    await drawn();
    expect(sigma.hidden.at(-1)).toEqual([false, false, false, false]);
    await click(button(t("brainstyFilters")));
    await click(button(t("brainstyShowAgents")));

    expect(sigma.hidden.at(-1)).toEqual([false, false, false, true]);
    expect(bridge.call).toHaveBeenCalledWith("store.delete", { key: AGENTS });
  });

  it("offers no agents filter when the network holds none of their files", async () => {
    await drawn();

    await click(button(t("brainstyFilters")));

    expect(named("button", t("brainstyShowAgents"))).toBeUndefined();
  });
});

describe("the corner of the view", () => {
  const toggle = (name: string) => need(named('button[role="switch"]', name));

  it("turns the travellers and the turning apart, and keeps them off for the next time", async () => {
    await drawn();
    await laid();
    await until(() => expect(sigma.turns.length).toBeGreaterThan(0));
    await click(button(t("brainstyLegend")));

    await click(toggle(t("brainstyTurning")));
    expect(sigma.turns.at(-1)).toBeNull();
    expect(toggle(t("brainstyTurning")).getAttribute("aria-checked")).toBe("false");
    expect(toggle(t("brainstyTravellers")).getAttribute("aria-checked")).toBe("true");
    expect(bridge.call).toHaveBeenCalledWith("store.set", { key: SPIN, value: "off" });
    await click(toggle(t("brainstyTravellers")));
    expect(bridge.call).toHaveBeenCalledWith("store.set", { key: TRAVEL, value: "off" });

    await unmount();
    sigma.turns = [];
    sigma.zoom = 0;
    await drawn();
    await laid();
    await frames();
    expect(sigma.turns.filter((one) => one !== null)).toEqual([]);

    await click(toggle(t("brainstyTurning")));
    await click(toggle(t("brainstyTravellers")));
    expect(bridge.call).toHaveBeenCalledWith("store.delete", { key: SPIN });
    expect(bridge.call).toHaveBeenCalledWith("store.delete", { key: TRAVEL });
  });

  it("opens as the person left Tisty's own view in 1.60.0, by the names it kept each choice under", async () => {
    const left: Record<string, string> = {
      "tisty.brainstyTravellers": "off",
      "tisty.brainstySpin": "off",
      "tisty.brainstyAgents": "shown",
      "tisty.brainstyLegend": "open",
    };
    const answers = bridge.call.getMockImplementation();
    bridge.call.mockImplementation((method: string, args: { key: string }) => {
      if (method === "store.list") return Promise.resolve({ items: Object.keys(left), next: null });
      return method === "store.get"
        ? Promise.resolve({ value: left[args.key] })
        : answers?.(method, args);
    });
    tisty.network = () =>
      Promise.resolve({
        ...small,
        nodes: [
          ...small.nodes,
          neuronOf({ id: "CLAUDE.md", kind: "doc", title: "CLAUDE", group: "a1" }),
        ],
        groups: [PROJECTS, groupOf({ id: "a1", name: "AGENTS", agents: true })],
      });
    await recalled([TRAVEL, SPIN, AGENTS, LEGEND]);

    await drawn();
    await laid();
    await frames();

    expect(button(t("brainstyLegend")).getAttribute("aria-expanded")).toBe("true");
    expect(toggle(t("brainstyTravellers")).getAttribute("aria-checked")).toBe("false");
    expect(toggle(t("brainstyTurning")).getAttribute("aria-checked")).toBe("false");
    expect(sigma.turns.filter((one) => one !== null)).toEqual([]);
    expect(sigma.hidden.at(-1)).toEqual([false, false, false, false]);
  });

  it("shows what a frame costs with Ctrl+Shift+M on any layout, and hides it again", async () => {
    const costs = () => into.textContent?.includes(fill("brainstyCost", "0.00", "0"));
    await drawn();

    await press("Ь", { code: "KeyM", ctrlKey: true, shiftKey: true });
    expect(costs()).toBe(true);
    await press("m", { ctrlKey: true });
    expect(costs()).toBe(true);
    await press("M", { ctrlKey: true, shiftKey: true });

    expect(costs()).toBe(false);
  });

  it("measures the cost again every second while it shows", async () => {
    let ms = 1;
    const cost = () => ({ ms: ms++, fps: 60 });
    await mount(
      <Corner
        network={small}
        groups={[]}
        motions={{ travel: true, spin: true }}
        onMotions={() => {}}
        costShown
        cost={cost}
      />,
    );
    const first = into.textContent;

    await act(() => new Promise((done) => setTimeout(done, 1100)));

    expect(first).toContain(fill("brainstyCost", "1.00", "60"));
    expect(into.textContent).toContain(fill("brainstyCost", "2.00", "60"));
  });
});
