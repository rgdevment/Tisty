import type { Network, Neuron } from "tisty-api";
import { beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ call: vi.fn() }));
vi.mock("../sdk/bridge.ts", () => bridge);

import { pictureOf as serve } from "../src/api/pictures.ts";
import { alikeOf } from "../src/core/guessing.ts";
import { EVERYTHING, hiddenBy } from "../src/core/sifting.ts";
import { standingOf } from "../src/core/standing.ts";
import { factsOf } from "../src/ui/facts.ts";
import { paletteFrom } from "../src/ui/graph/looks.ts";
import { legendOf } from "../src/ui/legend-keys.ts";
import { t } from "../src/words/index.ts";
import { card } from "./card.ts";

const task: Neuron = {
  id: "t1",
  kind: "task",
  title: "Buy the tickets",
  group: "home",
  state: "said-done",
  day: "2026-12-21",
};
const doc: Neuron = { ...task, id: "d1", kind: "doc", group: null, state: "open", day: null };

const network: Network = {
  nodes: [task, doc],
  edges: [[0, 1, 0]],
  near: null,
  leftOut: null,
  guessed: [{ from: 0, to: 1, score: 0.62, shared: ["bus", "ride≈rides"] }],
  groups: [{ id: "home", name: "Home", color: "green", agents: false }],
};

const palette = paletteFrom((name) => (name === "--tisty-hue-green" ? "#118844" : "#888888"));

beforeEach(() => bridge.call.mockReset());

describe("what the view reads of the links", () => {
  it("tells a task by its state, its days, its steps and what it is part of", () => {
    const facts = new Map(factsOf(task, card));
    expect(facts.get(t("brainstyFactState"))).toBe(
      `${t("brainstyStanding_live")} · ${t("brainstyDue_due-soon")}`,
    );
    expect(facts.get(t("brainstyFactPartOf"))).toBe("The trip");
    expect(facts.get(t("brainstyFactSteps"))).toMatch(/1.*3.*1/);
    expect(facts.has(t("brainstyFactDate"))).toBe(true);
    expect(facts.has(t("brainstyFactDeadline"))).toBe(false);
  });

  it("tells a document by its size and when it was made and written", () => {
    const facts = new Map(
      factsOf(doc, {
        ...card,
        kind: "doc",
        bytes: 47,
        words: 8,
        createdAt: "2026-12-01T12:00:00Z",
        changedAt: "2026-12-21T18:08:00Z",
      }),
    );
    for (const fact of ["brainstyFactSize", "brainstyFactMade", "brainstyFactWrote"] as const)
      expect(facts.get(t(fact)), fact).toBeTruthy();
  });

  it("draws a task said done as one still under way", () => {
    expect(standingOf(task)).toBe("live");
    expect(standingOf({ ...task, state: "done" })).toBe("done");
    expect(standingOf({ ...task, state: "dropped" })).toBe("archived");
    expect(standingOf({ ...task, state: null })).toBe("live");
  });

  it("names the words two nodes share", () => {
    expect(alikeOf(network, 0, [])).toEqual([{ node: 1, words: ["bus", "ride ≈ rides"] }]);
  });

  it("hides what was not touched lately, and what has no day", () => {
    const lately = { ...EVERYTHING, days: 7 };
    expect(hiddenBy(network, lately, new Date("2026-12-22T12:00:00Z"))).toEqual([false, true]);
    expect(hiddenBy(network, lately, new Date("2027-02-01T12:00:00Z"))).toEqual([true, true]);
  });

  it("counts in the legend the nodes of each group", () => {
    const { groups, alike } = legendOf(network, network.groups, palette);
    expect(groups).toEqual([{ id: "home", name: "Home", color: "#118844", count: 1 }]);
    expect(alike).not.toBeNull();
    expect(legendOf({ ...network, guessed: [] }, network.groups, palette).alike).toBeNull();
  });
});

describe("the picture of a file", () => {
  it("is the one Tisty made, and none when it has none", async () => {
    bridge.call.mockResolvedValueOnce({ image: "data:image/png;base64,AA==" });
    expect(await serve("a.png")).toBe("data:image/png;base64,AA==");
    expect(bridge.call).toHaveBeenCalledWith("links.getPreview", { id: "a.png" });
    bridge.call.mockResolvedValueOnce(null);
    await expect(serve("b.png")).rejects.toThrow("no picture");
  });
});
