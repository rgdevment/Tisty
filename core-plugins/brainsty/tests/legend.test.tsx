import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../src/bridge", () => ({ call }));

import type { Group, Network } from "../src/brainsty";
import { keep, recalled } from "../src/keeping";
import { fill, t } from "../src/locales";
import Legend, { LEGEND } from "../src/ui/brainsty/Legend";
import { legendOf } from "../src/ui/brainsty/legendKeys";
import { lineLook, nodeLook, type Palette } from "../src/ui/brainsty/looks";
import { groupOf, networkOf, neuronOf } from "./shapes";

const network = networkOf({ nodes: [] });
let into: HTMLElement;
let root: Root;
const drawn = async (left: string | null) => {
  call.mockImplementation(async (method: string) =>
    method === "store.list" ? { items: [LEGEND], next: null } : { value: left },
  );
  await recalled([LEGEND]);
  root = createRoot(into);
  await act(async () => root.render(<Legend network={network} groups={[]} />));
  return into.querySelector("button[aria-expanded]") as HTMLButtonElement;
};

beforeEach(() => {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  call.mockReset();
  call.mockResolvedValue(null);
  keep(LEGEND, null);
  call.mockClear();
  into = document.createElement("div");
});
afterEach(() => act(async () => root.unmount()));

describe("the legend", () => {
  it("tells Tisty when it is opened and when it is folded", async () => {
    const turn = await drawn(null);
    expect(turn.getAttribute("aria-expanded")).toBe("false");
    await act(async () => turn.click());
    expect(turn.getAttribute("aria-expanded")).toBe("true");
    expect(call).toHaveBeenLastCalledWith("store.set", { key: LEGEND, value: "open" });
    await act(async () => turn.click());
    expect(call).toHaveBeenLastCalledWith("store.delete", { key: LEGEND });
  });

  it("starts open when the person left it open", async () => {
    expect((await drawn("open")).getAttribute("aria-expanded")).toBe("true");
  });
});

const palette: Palette = {
  bg: "#ffffff",
  ink: "#111111",
  soft: "#555555",
  faint: "#999999",
  accent: "#2266ff",
  tag: "#aa44ff",
  file: "#888888",
  hues: { teal: "#11aa99", orange: "#ff8800", pink: "#ff66aa", amber: "#ffbb00" },
};

const painted = networkOf({
  nodes: [
    { id: "a.md", kind: "doc", title: "A", group: "f1" },
    { id: "b.md", kind: "doc", title: "B", group: "f1" },
    { id: "01A", kind: "task", title: "bread", group: "l1", state: "open" },
    { id: "01B", kind: "task", title: "milk", group: "plain", state: "done" },
    { id: "#home", kind: "tag", title: "home" },
  ],
  edges: [
    [0, 1, 1],
    [2, 4, 3],
  ],
});

const groups: Group[] = [
  groupOf({ id: "l1", name: "Casa", color: "orange" }),
  groupOf({ id: "f1", name: "Proyectos", color: "teal" }),
  groupOf({ id: "plain", name: "Sin color", color: null }),
  groupOf({ id: "empty", name: "Vac\u00eda", color: "pink" }),
];

const theirs = networkOf({
  ...painted,
  nodes: [...painted.nodes, { id: "CLAUDE.md", kind: "doc", title: "CLAUDE", group: "a1" }],
  guessed: [{ from: 0, to: 2, score: 0.7, shared: ["bread"] }],
});
const agents: Group[] = [
  ...groups,
  groupOf({ id: "a1", name: "AGENTS", color: "teal", agents: true }),
];

describe("what the legend says", () => {
  const legend = legendOf(painted, groups, palette);

  it("names only the kinds in the network, drawn as the network draws them", () => {
    expect(legend.kinds.map((one) => one.kind)).toEqual(["doc", "task", "tag"]);
    const task = nodeLook(neuronOf({ id: "", kind: "task", title: "" }), undefined, palette);
    expect(legend.kinds[1]).toEqual({ kind: "task", ...task });
    expect(legend.kinds[0].shape).toBe("square");
  });

  it("names the coloured folders and lists in the network, the fullest first", () => {
    expect(legend.groups).toEqual([
      { id: "f1", name: "Proyectos", color: "#11aa99", count: 2 },
      { id: "l1", name: "Casa", color: "#ff8800", count: 1 },
    ]);
  });

  it("shows each state fading as the network fades it", () => {
    expect(legend.standings.map((one) => one.standing)).toEqual(["live", "done", "archived"]);
    expect(legend.standings[0].color).toBe("rgba(34, 102, 255, 1)");
    expect(legend.standings[2].size).toBeLessThan(legend.standings[0].size);
  });

  it("names only the lines in the network, dashed where the network dashes them", () => {
    expect(legend.alike).toBeNull();
    expect(legend.outside).toBeNull();
    expect(legend.lines).toEqual([
      { tie: "mention", color: lineLook("mention", palette).color, size: 1.2, dashed: true },
      { tie: "tag", color: lineLook("tag", palette).color, size: 0.4, dashed: false },
    ]);
  });

  it("names the agents' files apart, quietly, and the amber curve of the guesses", () => {
    const told = legendOf(theirs, agents, palette);

    expect(told.outside).toEqual({ color: "rgba(153, 153, 153, 0.5)", count: 1 });
    expect(told.groups.map((one) => one.id)).not.toContain("a1");
    expect(told.alike).toEqual({ color: "rgba(255, 187, 0, 0.95)", size: 1.5 });
  });
});

describe("the legend once open", () => {
  const show = async (network: Network, groups: readonly Group[]) => {
    for (const [hue, colour] of Object.entries(palette.hues))
      document.documentElement.style.setProperty(`--tisty-hue-${hue}`, colour);
    keep(LEGEND, "open");
    root = createRoot(into);
    await act(async () => root.render(<Legend network={network} groups={groups} />));
  };

  it("shows kinds, colours, states and lines, leaving out what is empty", async () => {
    await show(painted, groups);

    for (const said of [
      t("brainstyOne_doc"),
      "Proyectos",
      t("brainstyStanding_archived"),
      t("brainstyTie_mention"),
    ])
      expect(into.textContent).toContain(said);
    expect(into.textContent).not.toContain("Vac\u00eda");
    expect(into.textContent).not.toContain(t("brainstyLegendAgents"));
    expect(into.querySelector('[role="switch"]')).toBeNull();
  });

  it("says what the amber curve and the agents' files mean, to the pointer and to a screen reader", async () => {
    await show(theirs, agents);

    for (const [label, what] of [
      [t("brainstyAlike"), t("brainstyAlikeWhat")],
      [t("brainstyLegendAgents"), t("brainstyLegendAgentsWhat")],
    ]) {
      const row = into.querySelector(`p[title="${what}"]`);
      expect(row?.textContent).toContain(label);
      expect(row?.textContent).toContain(what);
    }
  });

  it("shows the first six colours and the rest on asking", async () => {
    const many: Group[] = Array.from({ length: 10 }, (_, at) =>
      groupOf({ id: `g${at}`, name: `Lista ${at}`, color: "teal" }),
    );
    const crowded = networkOf({
      nodes: many.map((one) => ({ id: one.id, kind: "task", title: one.name, group: one.id })),
      edges: [],
    });
    await show(crowded, many);
    const named = (name: string) =>
      [...into.querySelectorAll("button")].find((one) => one.textContent === name);

    expect(into.textContent).not.toContain("Lista 9");
    await act(async () => named(fill("brainstyLegendMore", "4"))?.click());
    expect(into.textContent).toContain("Lista 9");
    await act(async () => named(t("brainstyLegendFewer"))?.click());

    expect(into.textContent).not.toContain("Lista 9");
  });
});
