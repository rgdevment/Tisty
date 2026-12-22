import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { CALL_TIMEOUT_MS } from "../plugins/bridge";
import { askedOf } from "../plugins/opening";

interface Method {
  name: string;
  examples: { name: string; params: { name: string; value: unknown }[] }[];
  "x-tisty-limits": { timeoutMs: number };
}

const CONTRACT = JSON.parse(
  readFileSync(resolve(process.cwd(), "../packages/tisty-api/contract/openrpc.json"), "utf8"),
) as { methods: Method[] };

const OPEN = CONTRACT.methods.find((one) => one.name === "ui.open") as Method;
const ID = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";

describe("the plugin API contract against the window", () => {
  it("lets every ui.open example through unchanged", () => {
    expect(OPEN.examples.length).toBeGreaterThan(0);
    for (const example of OPEN.examples) {
      const args = Object.fromEntries(example.params.map(({ name, value }) => [name, value]));
      expect(askedOf(args), example.name).toEqual(args);
    }
  });

  it("refuses two of the four at once", () => {
    expect(askedOf({ task: ID, doc: ID })).toBeUndefined();
    expect(askedOf({ tag: "a", file: "b" })).toBeUndefined();
  });

  it("refuses a folder without a file", () => {
    expect(askedOf({ task: ID, folder: true })).toBeUndefined();
    expect(askedOf({ folder: true })).toBeUndefined();
  });

  it("refuses an id of 201 characters and keeps one of 200", () => {
    expect(askedOf({ doc: "a".repeat(201) })).toBeUndefined();
    expect(askedOf({ doc: "a".repeat(200) })).toEqual({ doc: "a".repeat(200) });
  });

  it("refuses an unknown field", () => {
    expect(askedOf({ task: ID, colour: "red" })).toBeUndefined();
  });

  it("tells the same wait the bridge keeps for every method", () => {
    for (const method of CONTRACT.methods) {
      expect(method["x-tisty-limits"].timeoutMs, method.name).toBe(CALL_TIMEOUT_MS);
    }
  });
});
