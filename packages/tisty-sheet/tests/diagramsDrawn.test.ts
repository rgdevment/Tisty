import { describe, expect, it } from "vitest";
import { drawing } from "../src/diagrams";

describe("a diagram Mermaid itself draws", () => {
  it("wears its colours in the drawing, with none held in a variable", async () => {
    const svg = await drawing("sequenceDiagram\n  Ana->>Luis: hola", false);
    expect(svg).toContain("#ececff");
    expect(svg).toContain("Luis");
    expect(svg).not.toContain("var(--");
  });

  it("keeps the bars a Gantt always had on each sheet, unless its author names a theme", async () => {
    const plan = "gantt\n  dateFormat YYYY-MM-DD\n  Cajas :a, 2026-01-01, 6d";
    expect(await drawing(plan, false)).toContain("#8a90dd");
    expect(await drawing(plan, true)).toContain("#595b5b");
    const forest = await drawing(`---\nconfig:\n  theme: forest\n---\n${plan}`, false);
    expect(forest).toContain("Cajas");
    expect(forest).not.toContain("#8a90dd");
  });

  it("keeps the look of a theme its author named, and takes no task for a theme", async () => {
    const said = "sequenceDiagram\n  Ana->>Luis: hola";
    const named = await drawing(`%%{init: {'theme':'default'}}%%\n${said}`, false);
    expect(named).toContain("#ececff");
    const plan = "gantt\n  dateFormat YYYY-MM-DD\n  Elegir theme :a, 2026-01-01, 3d";
    expect(await drawing(plan, false)).toContain("#8a90dd");
  });

  it("still draws, with its words, one that asks to look drawn by hand", async () => {
    const svg = await drawing(
      "---\nconfig:\n  look: handDrawn\n---\nstateDiagram-v2\n  Quieto --> Andando: sale",
      false,
    );
    for (const word of ["Quieto", "Andando", "sale"]) expect(svg).toContain(word);
  });
});
