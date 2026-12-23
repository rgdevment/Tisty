import type { Drawing } from "tisty-api";
import { describe, expect, it, vi } from "vitest";
import { drawing } from "../../../core-plugins/diagrams/src/drawing";
import { pictureOf, STARTS, startOf } from "../../../core-plugins/diagrams/src/studio/read";
import { drawing as native } from "../../../packages/tisty-sheet/src/diagrams";

const bridge = vi.hoisted(() => ({
  draws: vi.fn(),
  hello: vi.fn().mockResolvedValue({ look: { theme: {}, dark: false, language: "en" } }),
  onLook: vi.fn(),
}));
vi.mock("../../../core-plugins/diagrams/src/bridge", () => bridge);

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
    }
  });

  it.each(Object.entries(SAMPLES))(
    "answers Tisty the same width in letters as its own drawing of %s says",
    async (_, source) => {
      await import("../../../core-plugins/diagrams/src/picture");
      const answer = bridge.draws.mock.calls[0][0] as (asked: unknown) => Promise<Drawing>;
      const said = Number(
        /--diagram-wide:([\d.]+)em/.exec((await native(source, false)) ?? "")?.[1],
      );

      expect(said).toBeGreaterThan(0);
      for (const dark of [false, true])
        expect((await answer({ source, dark, width: 600 })).letters).toBe(said);
    },
  );
});
