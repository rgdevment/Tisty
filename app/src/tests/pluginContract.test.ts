import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { BridgeRefusal, CALL_TIMEOUT_MS } from "../plugins/bridge";
import { refused, SAID_BY_TISTY } from "../plugins/methods";
import { askedOf } from "../plugins/opening";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
}));

interface Method {
  name: string;
  examples: { name: string; params: { name: string; value: unknown }[] }[];
  "x-tisty-limits": { timeoutMs: number };
}

const CONTRACT = JSON.parse(
  readFileSync(resolve(process.cwd(), "../packages/tisty-api/contract/openrpc.json"), "utf8"),
) as { methods: Method[]; components: { errors: Record<string, unknown> } };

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

function thrownBy(error: unknown): unknown {
  try {
    refused(error);
  } catch (thrown) {
    return thrown;
  }
}

describe("the refusals of the contract against the window", () => {
  it("passes through every published word but the ones the window tells itself", () => {
    const published = Object.keys(CONTRACT.components.errors).filter(
      (word) => !["failed", "timeout", "stopped"].includes(word),
    );
    expect([...SAID_BY_TISTY].sort()).toEqual(published.sort());
  });

  it("tells a call Rust cancelled as a timeout", () => {
    expect(thrownBy("cancelled")).toBeInstanceOf(BridgeRefusal);
    expect(thrownBy("cancelled")).toMatchObject({ code: "timeout" });
  });

  it("tells a word it does not know as failed", () => {
    expect(thrownBy("surprise")).toBeInstanceOf(BridgeRefusal);
    expect(thrownBy("surprise")).toMatchObject({ code: "failed" });
  });

  it("keeps every word Tisty says as it is", () => {
    expect(SAID_BY_TISTY.length).toBeGreaterThan(0);
    for (const word of SAID_BY_TISTY) {
      expect(thrownBy(word), word).toBeInstanceOf(BridgeRefusal);
      expect(thrownBy(word), word).toMatchObject({ code: word });
    }
  });
});
