import { describe, expect, it, vi } from "vitest";
import { fenced, fencesOf, firstWords, freshFence, titleOf } from "../src/starting";

// `⏎` is a line break, so a whole document fits on its line.
const unfolded = (said: string) => said.replace(/⏎/g, "\n");
const lines = (table: string) => table.split("\n").filter((line) => line.trim());

// One per line: a document → where each diagram block starts, in bytes, and what it says.
// `diagrams_test.rs` checks the core against the same table.
const FENCES = String.raw`
# T⏎⏎${"```"}mermaid⏎a⏎${"```"} → 5:a⏎
# Ñu⏎${"```"}mmd⏎b⏎c⏎${"```"}⏎${"```"}mermaid⏎d⏎${"```"} → 6:b⏎c⏎ | 21:d⏎
~~~~ mermaid⏎x⏎~~~⏎y⏎~~~~ → 0:x⏎~~~⏎y⏎
${"```"}js⏎${"```"}mermaid⏎${"```"} →
${"```"}Mermaid⏎a⏎${"```"} →
   ${"```"}mermaid⏎sin cerrar⏎ → 3:sin cerrar⏎
# Compras⏎⏎leche⏎⏎${"```"}mermaid⏎a⏎${"```"} → 18:a⏎
> ${"```"}mermaid⏎> a⏎> ${"```"} → 2:a⏎
- item⏎⏎  ${"```"}mermaid⏎  b⏎  ${"```"} → 10:b⏎
> ${"```"}mermaid⏎> a⏎> ${"```"}⏎⏎${"```"}mermaid⏎c⏎${"```"} → 2:a⏎ | 24:c⏎
> - ${"```"}mermaid⏎>   d⏎>   ${"```"} → 4:d⏎
    ${"```"}mermaid⏎    x⏎    ${"```"} →
> ${"```"}mermaid⏎> a⏎⏎${"```"}mermaid⏎c⏎${"```"} → 2:a⏎ | 18:c⏎
- ${"```"}mermaid⏎  a⏎⏎${"```"}mermaid⏎c⏎${"```"} → 2:a⏎⏎ | 18:c⏎
`;

describe("finding the diagram blocks of a document", () => {
  it("finds them as the core does: where each starts, in bytes, and its lines", () => {
    for (const case_ of lines(FENCES)) {
      const [text, said = ""] = case_.split(" →");
      const found = fencesOf(unfolded(text)).map((one) => `${one.at}:${one.source}`);
      const expected = said.trim() ? said.split(" | ").map((one) => unfolded(one.trim())) : [];
      expect(found, case_).toEqual(expected);
    }
  });
});

describe("finding blocks past what the table holds", () => {
  it("keeps an inner fence of a CRLF tilde block, passes another language and takes no text", () => {
    expect(fencesOf("~~~~ mermaid\r\nx\r\n~~~\r\ny\r\n~~~~")).toEqual([
      { at: 0, source: "x\n~~~\ny\n" },
    ]);
    expect(fencesOf("```chart\na\n```\n```mermaid\na\n```")).toEqual([{ at: 15, source: "a\n" }]);
    expect(fencesOf("")).toEqual([]);
  });
});

// One per line: the text before → after → which block saying `a` is the new one (-1 for none).
const FRESH = String.raw`
# T → # T⏎${"```"}mermaid⏎a⏎${"```"} → 0
# T⏎${"```"}mermaid⏎a⏎${"```"} → # T⏎${"```"}mermaid⏎a⏎${"```"}⏎${"```"}mermaid⏎a⏎${"```"} → 1
# T⏎${"```"}mermaid⏎b⏎${"```"} → # T⏎${"```"}mermaid⏎a⏎${"```"}⏎${"```"}mermaid⏎b⏎${"```"} → 0
# T → # T⏎${"```"}mermaid⏎b⏎${"```"} → -1
`;

describe("telling which diagram was just written", () => {
  it("takes the block saying it that the text before did not have at its place", () => {
    for (const case_ of lines(FRESH)) {
      const [before, after, nth] = case_.split(" → ").map((one) => unfolded(one.trim()));
      expect(freshFence(before, after, "a\n")?.nth ?? -1, case_).toBe(Number(nth));
    }
  });
});

// One per line: a diagram → the words that tell it apart in a list.
const FIRST = `
mindmap⏎  root((Idea)) → root((Idea))
---⏎title: Pagos⏎---⏎%% nota⏎flowchart TD⏎%% otra⏎⏎  A --> B → A --> B
erDiagram → 
`;

// One per line: a diagram → its own title, when Mermaid gives it one.
const TITLED = `
---⏎title: "Ventas del mes"⏎---⏎flowchart TD⏎  A --> B → Ventas del mes
pie title Gastos⏎  "Casa" : 35 → Gastos
gantt⏎  title Mudanza⏎  dateFormat YYYY-MM-DD → Mudanza
flowchart TD⏎  A[title] --> B →
---⏎title:⏎config:⏎  theme: dark⏎---⏎flowchart TD →
gantt⏎  title⏎  dateFormat YYYY-MM-DD →
`;

describe("telling diagrams apart in a list", () => {
  it("names a diagram by its own title, from its front matter or its title line", () => {
    for (const case_ of lines(TITLED)) {
      const [source, said = ""] = case_.split(" →");
      expect(titleOf(unfolded(source)), case_).toBe(said.trim());
    }
    expect(titleOf("\uFEFFpie title Gastos")).toBe("Gastos");
  });

  it("finds no title at once in a source padded with blank lines", () => {
    const began = vi.getRealSystemTime();
    expect(titleOf(`---${"\n ".repeat(2_500)}`)).toBe("");
    expect(titleOf(`${"\n".repeat(100_000)}x`)).toBe("");
    expect(vi.getRealSystemTime() - began).toBeLessThan(1_000);
  });

  it("takes the first line after the header, past front matter and comments", () => {
    for (const case_ of lines(FIRST)) {
      const [source, said = ""] = case_.split(" →");
      expect(firstWords(unfolded(source)), case_).toBe(said.trim());
    }
  });

  it("fences a copy longer than any run of backticks it holds", () => {
    expect(fenced("graph TD\n")).toBe("```mermaid\ngraph TD\n```");
    expect(fenced("a\n  ````x\n")).toBe("`````mermaid\na\n  ````x\n`````");
  });
});
