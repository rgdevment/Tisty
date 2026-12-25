import mermaid from "mermaid";
import { beforeAll, describe, expect, it } from "vitest";
import { type Classes, readClasses, writeClasses } from "../src/classes";

// `⏎` is a line break, so a whole diagram fits on its line.
const unfolded = (said: string) => said.trim().replace(/⏎/g, "\n");
const lines = (table: string) => table.split("\n").filter((line) => line.trim());

const valid = async (source: string) =>
  Boolean(await mermaid.parse(source, { suppressErrors: true }));

beforeAll(() => {
  mermaid.initialize({ startOnLoad: false });
});

// Class diagrams as people write them, one per line: each is read and given back as written.
const WRITTEN = `
classDiagram⏎  direction LR⏎  class Animal {⏎    <<abstract>>⏎    +String name⏎    +makeSound() void⏎  }⏎  class Duck⏎  Animal <|-- Duck : hereda⏎  Animal "1" *-- "many" Leg : tiene⏎  Animal : +isMammal()⏎  Duck ..|> Swimmer⏎  <<interface>> Swimmer
classDiagram⏎  Animal o-- Zoo⏎  Animal --> Food⏎  Animal ..> Water⏎  Animal -- Owner⏎  Animal .. Ghost⏎  Zoo --* Animal⏎  %% una nota⏎  style Zoo fill:#f9f⏎  note for Zoo "abre a las 9"⏎
---⏎title: Tienda⏎---⏎classDiagram⏎  class Pedido~T~ {⏎    -List~T~ items⏎  }⏎  class Cliente:::vip
`;

// Diagrams the window cannot keep without changing them, one per line.
const REFUSED = `
classDiagram⏎  class A {⏎    +int x
classDiagram⏎  class A⏎  class A
classDiagram⏎  namespace Tienda {⏎    class A⏎    A --> B⏎  }
graph TD⏎  a --> b
`;

describe("reading a class diagram", () => {
  it("reads every diagram people write, Mermaid agrees, and gives it back as written", async () => {
    for (const case_ of lines(WRITTEN)) {
      const source = unfolded(case_);
      const diagram = readClasses(source);
      expect(diagram, case_).not.toBeNull();
      expect(writeClasses(diagram as Classes), case_).toBe(source);
      expect(await valid(source), case_).toBe(true);
    }
  });

  it("refuses what it cannot keep, so the window leaves it as text", () => {
    for (const case_ of lines(REFUSED)) expect(readClasses(unfolded(case_)), case_).toBeNull();
  });

  it("reads classes, members in braces or after a colon, notes and relations", () => {
    const diagram = readClasses(unfolded(lines(WRITTEN)[0])) as Classes;

    expect(diagram.direction).toBe("LR");
    expect(
      diagram.classes.map((one) => [one.name, one.note, one.members.map((m) => m.text)]),
    ).toEqual([
      ["Animal", "abstract", ["+String name", "+makeSound() void", "+isMammal()"]],
      ["Duck", null, []],
      ["Leg", null, []],
      ["Swimmer", "interface", []],
    ]);
    expect(
      diagram.links.map((one) => [
        one.left,
        one.leftCard,
        one.arrow,
        one.rightCard,
        one.right,
        one.label,
      ]),
    ).toEqual([
      ["Animal", "", "<|--", "", "Duck", "hereda"],
      ["Animal", "1", "*--", "many", "Leg", "tiene"],
      ["Duck", "", "..|>", "", "Swimmer", ""],
    ]);
  });
});

describe("the arrow between two classes", () => {
  const joined = (line: string) =>
    (readClasses(`classDiagram\n  ${line}`)?.links ?? []).map((one) => [
      one.left,
      one.leftCard,
      one.arrow,
      one.rightCard,
      one.right,
      one.label,
    ]);

  it.each([
    "<|--",
    "<|..",
    "--|>",
    "..|>",
    "*--",
    "--*",
    "o--",
    "--o",
    "-->",
    "<--",
    "..>",
    "<..",
    "--",
    "..",
  ])("is read whole when it is %s, and as Mermaid takes it", async (arrow) => {
    expect(joined(`A ${arrow} B`)).toEqual([["A", "", arrow, "", "B", ""]]);
    expect(joined(`A "1" ${arrow} "0..*" B : tiene`)).toEqual([
      ["A", "1", arrow, "0..*", "B", "tiene"],
    ]);
    expect(await valid(`classDiagram\n  A ${arrow} B`)).toBe(true);
  });

  it("is read with no space around it, the longest that fits", () => {
    expect(joined("A-->B")).toEqual([["A", "", "-->", "", "B", ""]]);
    expect(joined("A<|--B")).toEqual([["A", "", "<|--", "", "B", ""]]);
    expect(joined("A--ooB")).toEqual([["A", "", "--o", "", "oB", ""]]);
  });

  it("is not read when it is none of them, so the diagram stays as text", () => {
    for (const arrow of ["--->", "->", "--!>", "=="])
      expect(readClasses(`classDiagram\n  A ${arrow} B`), arrow).toBeNull();
  });
});

describe("a class diagram written on one line", () => {
  it("is left to Mermaid, and stays read once it has lines of its own", () => {
    expect(readClasses("classDiagram; class A")).toBeNull();
    expect(readClasses("classDiagram\n  class A")?.classes).toHaveLength(1);
  });
});
