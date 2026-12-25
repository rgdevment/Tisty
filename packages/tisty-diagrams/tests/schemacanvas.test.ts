import { describe, expect, it } from "vitest";
import { readSchema, type Schema, writeSchema } from "../src/schema";
import { schemaJointsOf, schemaScene } from "../src/schemalayout";
import { type Picked, schemaPickedRemoved } from "../src/scheming";

const SCHEMA =
  "erDiagram\n  a ||--o{ b : tiene\n  b }|..o| c : usa\n  a {\n    int id PK\n  }\n  b {\n    int id PK\n    int a_id FK\n  }\n  c {\n    int id\n  }\n";

const read = (source = SCHEMA): Schema => {
  const schema = readSchema(source);
  if (!schema) throw new Error("not a schema");
  return schema;
};

describe("a schema on the canvas", () => {
  it("takes out what is chosen, or nothing when nothing is", () => {
    const cases: [Picked, string | null][] = [
      [null, null],
      [{ kind: "table", name: "c" }, "erDiagram\n  a ||--o{ b : tiene\n"],
      [{ kind: "tables", names: ["a", "c"] }, "erDiagram\n  b {\n"],
      [{ kind: "column", table: "b", index: 1 }, "    int id PK\n  }\n  c {"],
      [{ kind: "relation", index: 0 }, "erDiagram\n  b }|..o| c : usa\n"],
    ];
    for (const [picked, starts] of cases) {
      const made = schemaPickedRemoved(read(), picked);
      if (starts === null) expect(made).toBeNull();
      else expect(writeSchema(made?.schema ?? read()), JSON.stringify(picked)).toContain(starts);
    }
  });

  it("draws each relation solid when identifying, with how many on each end", () => {
    expect(
      schemaJointsOf(read()).map((one) => [
        one.from,
        one.to,
        one.dashed,
        one.startLabel,
        one.endLabel,
      ]),
    ).toEqual([
      ["a", "b", false, "1", "0..N"],
      ["b", "c", true, "1..N", "0..1"],
    ]);
    expect(schemaScene(read()).laid.at.size).toBe(3);
  });
});
