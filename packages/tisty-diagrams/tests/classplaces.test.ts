import mermaid from "mermaid";
import { beforeAll, describe, expect, it } from "vitest";
import { type Classes, readClasses, writeClasses } from "../src/classes";
import { PALETTES, svgOf } from "../src/picture";
import { pictureOf } from "../src/pictures";
import { classJointsOf, classLaid, classScene } from "../src/scenes";

const unfolded = (said: string) => said.trim().replace(/⏎/g, "\n");
const valid = async (source: string) =>
  Boolean(await mermaid.parse(source, { suppressErrors: true }));
beforeAll(() => {
  mermaid.initialize({ startOnLoad: false });
});

const PLACED = unfolded(
  'classDiagram⏎  class Animal {⏎    +String name⏎  }⏎  class Duck⏎  Animal "1" <|-- "many" Duck : hereda⏎  %% tisty: Animal 10 20⏎  %% tisty: Duck -40 300',
);
const placed = () => readClasses(PLACED) as Classes;

describe("classes where they were put", () => {
  it("reads each class's place and gives the diagram back as written", async () => {
    expect(placed().places.map((one) => [one.id, one.x, one.y])).toEqual([
      ["Animal", 10, 20],
      ["Duck", -40, 300],
    ]);
    expect(writeClasses(placed())).toBe(PLACED);
    expect(classLaid(placed()).get("Duck")).toMatchObject({ x: -40, y: 300 });
    expect(await valid(PLACED)).toBe(true);
  });

  it("draws the picture from the places, with each relation's head and cardinalities", () => {
    const scene = classScene(placed());
    const picture = pictureOf(PLACED);
    const svg = picture ? svgOf(picture, PALETTES.light, null, "sans-serif") : "";

    expect(scene.laid.at.get("Duck")).toMatchObject({ x: 40, y: 320 });
    expect(classJointsOf(placed())[0]).toMatchObject({
      from: "Duck",
      to: "Animal",
      end: "triangle",
      startLabel: "many",
      endLabel: "1",
    });
    expect(svg).toContain('marker-end="url(#triangle)"');
    expect(svg).toContain(">many<");
  });
});
