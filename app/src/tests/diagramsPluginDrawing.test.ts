import { Position as TheirSide, getSmoothStepPath as theirPath } from "@xyflow/system";
import { describe, expect, it, vi } from "vitest";
import { drawer } from "../../../core-plugins/diagrams/src/ui/drawing";
import { measured } from "../../../core-plugins/diagrams/src/ui/measured";
import { pictureOf, STARTS, startOf } from "../../../core-plugins/diagrams/src/ui/studio/read";
import { getSmoothStepPath, Position } from "../../../packages/tisty-diagrams/src/smoothstep";
import { drawing as native } from "../../../packages/tisty-sheet/src/diagrams";

const mermaid = vi.fn();
const drawing = drawer(mermaid);

const SAMPLES = {
  flow: "flowchart LR\n  A[Start] --> B{OK?}\n  B -->|yes| C((End))\n  B -.-> D[(Base)]\n",
  mind: "mindmap\n  root((Idea))\n    One\n      Leaf\n    Two\n",
  er: "erDiagram\n  cliente {\n    int id PK\n    string nombre\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n",
  classes:
    "classDiagram\n  class Animal {\n    <<abstract>>\n    +String name\n  }\n  class Duck\n  Animal <|-- Duck : inherits\n",
};

// The same drawing is named `tisty-diagram-N` by Tisty's own code and `diagram-N` by the plugin.
const unnamed = (svg: string | null) =>
  svg?.replace(/(?:tisty-)?diagram-\d+/g, "diagram-N") ?? null;

describe("the diagrams plugin", () => {
  const cases = [
    ...Object.entries(SAMPLES),
    ...STARTS.filter((kind) => pictureOf(startOf(kind, "en"))).map(
      (kind) => [`start ${kind}`, startOf(kind, "en")] as const,
    ),
  ];

  it.each(cases)("is, in light and dark, what Tisty draws for %s", async (_, source) => {
    for (const dark of [false, true]) {
      const mine = await drawing(source, dark);
      const theirs = await native(source, dark);

      expect(mine, `${dark ? "dark" : "light"}`).toMatch(/^<svg style="--diagram-wide:/);
      expect(unnamed(mine)).toBe(unnamed(theirs));
      expect(mermaid).not.toHaveBeenCalled();
    }
  });

  it.each(Object.entries(SAMPLES))(
    "answers Tisty the same width in letters as its own drawing of %s says",
    async (_, source) => {
      const said = Number(
        /--diagram-wide:([\d.]+)em/.exec((await native(source, false)) ?? "")?.[1],
      );

      expect(said).toBeGreaterThan(0);
      for (const dark of [false, true])
        expect(measured((await drawing(source, dark)) ?? "").letters).toBe(said);
    },
  );
});

describe("the stepped lines of the studio", () => {
  const SIDES = ["Left", "Top", "Right", "Bottom"] as const;
  const FAR = [0, 5, 17, 18, 19, 36, 40, -18, -7.5, 120, 333.3, -250];
  const CENTERS = [
    {},
    { centerX: 60 },
    { centerY: -30 },
    { centerX: 10, centerY: 10 },
    { centerX: 0, centerY: 0 },
  ];

  it.each(SIDES.flatMap((from) => SIDES.map((to) => [from, to] as const)))(
    "are the ones of React Flow, number by number, from %s to %s",
    (from, to) => {
      expect(Position[from]).toBe(TheirSide[from]);
      for (const targetX of FAR)
        for (const targetY of FAR)
          for (const center of CENTERS) {
            const step = {
              sourceX: 0,
              sourceY: 0,
              sourcePosition: TheirSide[from],
              targetX,
              targetY,
              targetPosition: TheirSide[to],
              borderRadius: 6,
              offset: 18,
              ...center,
            };
            expect(getSmoothStepPath(step)).toEqual(theirPath(step).slice(0, 3));
          }
    },
  );
});
