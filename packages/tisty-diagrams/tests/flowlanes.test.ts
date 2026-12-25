import mermaid from "mermaid";
import { beforeAll, describe, expect, it } from "vitest";
import { type Flow, readFlow, writeFlow } from "../src/flow";
import { type FlowAltered, groupRenamed } from "../src/flowing";
import { looksOf, nodeStyled } from "../src/flowstyles";
import { PALETTES, svgOf } from "../src/picture";
import { pictureOf } from "../src/pictures";
import { flowScene, lanesOf } from "../src/scenes";

const unfolded = (said: string) => said.trim().replace(/⏎/g, "\n");
const lines = (table: string) => table.split("\n").filter((line) => line.trim());
const valid = async (source: string) =>
  Boolean(await mermaid.parse(source, { suppressErrors: true }));
const written = (flow: Flow, made: FlowAltered | null) =>
  writeFlow({ ...flow, body: made?.body ?? flow.body, places: made?.places ?? flow.places });

beforeAll(() => {
  mermaid.initialize({ startOnLoad: false });
});

const LANED = unfolded(
  "flowchart LR⏎  subgraph cli [Cliente]⏎    A[Pide]⏎  end⏎  subgraph caja [Caja]⏎    B[Cobra]⏎  end⏎  A --> B⏎  C[Fuera]⏎  %% tisty: cli 0 0 260 480⏎  %% tisty: caja 300 0 260 480⏎  %% tisty: A 40 60⏎  %% tisty: B 340 60⏎  %% tisty: C 700 60",
);
const laned = () => readFlow(LANED) as Flow;

describe("lanes", () => {
  it("reads a lane's size from its place and gives it back as written", async () => {
    const flow = laned();

    expect(lanesOf(flow).map((one) => [one.id, one.rect, one.across])).toEqual([
      ["cli", { x: 0, y: 0, wide: 260, tall: 480 }, false],
      ["caja", { x: 300, y: 0, wide: 260, tall: 480 }, false],
    ]);
    expect(writeFlow(flow)).toBe(LANED);
    expect(await valid(LANED)).toBe(true);
  });

  it("draws a lane at its size in the picture, wherever the shapes are", () => {
    const scene = flowScene(laned());
    const picture = pictureOf(LANED);

    expect(scene.groups.map((one) => [one.key, one.rect])).toEqual([
      ["cli", { x: 40, y: 40, wide: 260, tall: 480 }],
      ["caja", { x: 340, y: 40, wide: 260, tall: 480 }],
    ]);
    expect(picture ? svgOf(picture, PALETTES.dark, null, "sans-serif") : "").toContain(">Caja<");
  });
});

// One per line: the style line a node has (`-` for none) → what is set → the line it is left with.
const STYLED = `
- → fill=#dbeafe color=#1e3a8a → style A fill:#dbeafe,color:#1e3a8a
style A fill:#f00,stroke-width:4px → fill=#dcfce7 → style A fill:#dcfce7,stroke-width:4px
style A fill:#f00,stroke:#000 → fill= → style A stroke:#000
style A fill:#f00 → fill= → -
- → stroke= → -
style A fill:rgb(255,0,0) → stroke=#dc2626 → style A fill:rgb(255,0,0),stroke:#dc2626
style A fill:#f00⏎  style A stroke:#000,fill:#0f0 → color=#111 → style A fill:#0f0,stroke:#000,color:#111
`;

describe("colouring a node", () => {
  it("sets or takes off a colour in the node's own style line, keeping the rest of it", async () => {
    for (const case_ of lines(STYLED)) {
      const [line, what, left] = case_.split(" → ").map((one) => one.trim());
      const source = unfolded(`flowchart LR⏎  A[Uno] --> B${line === "-" ? "" : `⏎  ${line}`}`);
      const flow = readFlow(source) as Flow;
      const change = Object.fromEntries(
        what.split(" ").map((one) => {
          const [key, value] = one.split("=");
          return [key, value || null];
        }),
      );
      const text = written(flow, nodeStyled(flow, "A", change));
      expect(
        text
          .split("\n")
          .filter((one) => one.includes("style"))
          .join("|") || "-",
        case_,
      ).toBe(left === "-" ? "-" : `  ${left}`);
      // What Mermaid did not read before, such as unescaped commas, it still does not; the text is kept.
      expect(await valid(text), case_).toBe(await valid(source));
    }
  });

  it("reads the colours each node's style line gives it", () => {
    const flow = readFlow(
      "flowchart LR\n  A --> B\n  style A fill:#fff,stroke:#000,color:#111\n  style B stroke-width:2px",
    ) as Flow;

    expect(looksOf(flow).get("A")).toEqual({ fill: "#fff", stroke: "#000", color: "#111" });
    expect(looksOf(flow).get("B")).toEqual({});
    const twice = readFlow("flowchart LR\n  A\n  style A fill:#f00\n  style A fill:#0f0") as Flow;
    expect(looksOf(twice).get("A")).toEqual({ fill: "#0f0" });
  });
});

describe("a lane named by several words and no id", () => {
  const flowOf = (rest = "") =>
    readFlow(unfolded(`flowchart LR⏎  subgraph one two⏎    A --> B⏎  end${rest}`)) as Flow;

  it.each([
    ["", "g1"],
    ["⏎  subgraph g1 [Otro]⏎    C⏎  end", "g2"],
    ["⏎  g1[Otro]", "g2"],
    ["⏎  g1[Otro]⏎  subgraph g2 [Más]⏎    C⏎  end", "g3"],
  ])("takes an id nothing else has when renamed, beside %j", async (rest, id) => {
    const flow = flowOf(rest);

    const made = groupRenamed(flow, "one two", "Three (four)");
    const text = written(flow, made);
    const read = readFlow(text) as Flow;

    expect(text).toContain(`subgraph ${id} ["Three (four)"]`);
    expect(made.picked).toEqual({ kind: "group", id });
    expect(await valid(text)).toBe(true);
    expect(read.groups.find((one) => one.id === id)?.title).toBe("Three (four)");
    expect(
      read.nodes.filter((one) => one.id === "A" || one.id === "B").map((one) => one.group),
    ).toEqual([id, id]);
  });

  it("keeps an id of one word", () => {
    const flow = readFlow(unfolded("flowchart LR⏎  subgraph Solo⏎    A⏎  end")) as Flow;

    expect(written(flow, groupRenamed(flow, "Solo", "Two words"))).toContain(
      "subgraph Solo [Two words]",
    );
  });
});
