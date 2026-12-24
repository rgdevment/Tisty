import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { NUMBERS } from "../plugins/api";
import { BridgeRefusal, CALL_TIMEOUT_MS } from "../plugins/bridge";
import { refused, writes } from "../plugins/methods";
import { askedOf } from "../plugins/opening";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
}));

interface Method {
  name: string;
  examples: { name: string; params: { name: string; value: unknown }[] }[];
  "x-implemented-by": string[];
  "x-tisty-limits": { timeoutMs?: number };
  "x-tisty-asks-the-person"?: boolean;
}

const CONTRACT = JSON.parse(
  readFileSync(resolve(process.cwd(), "../packages/tisty-api/contract/openrpc.json"), "utf8"),
) as {
  methods: Method[];
  components: { errors: Record<string, { code: number; message: string }> };
};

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

  it("refuses the names each kind had before, and a folder where there is no file", () => {
    expect(askedOf({ task: ID })).toBeUndefined();
    expect(askedOf({ kind: "task", id: ID, inFolder: true })).toBeUndefined();
  });

  it("refuses an id of 201 characters and keeps one of 200", () => {
    expect(askedOf({ kind: "doc", id: "a".repeat(201) })).toBeUndefined();
    const longest = { kind: "doc", id: "a".repeat(200) };
    expect(askedOf(longest)).toEqual(longest);
  });

  it("refuses an unknown field", () => {
    expect(askedOf({ kind: "task", id: ID, colour: "red" })).toBeUndefined();
  });

  it("tells the wait the bridge keeps for every method Tisty or the window answers, and none for a write", () => {
    const answered = CONTRACT.methods.filter((one) => !one["x-implemented-by"].includes("plugin"));
    const asking = answered.filter((one) => one["x-tisty-asks-the-person"] === true);
    expect(asking.length).toBeGreaterThan(0);
    expect(answered.length).toBeGreaterThan(asking.length);
    for (const method of answered) {
      // The window of a block writes this one itself, apart from the ones Tisty does.
      const written = writes(method.name) || method.name === "block.update";
      const waits = method["x-tisty-asks-the-person"] || written ? undefined : CALL_TIMEOUT_MS;
      expect(method["x-tisty-limits"].timeoutMs, method.name).toBe(waits);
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
  it("numbers every word as the contract does, and no other", () => {
    const published = Object.fromEntries(
      Object.entries(CONTRACT.components.errors).map(([word, { code }]) => [word, code]),
    );
    expect(NUMBERS).toEqual(published);
  });

  it("tells a call Rust cancelled as a timeout", () => {
    expect(thrownBy({ code: 3, message: "timeout" })).toBeInstanceOf(BridgeRefusal);
    expect(thrownBy({ code: 3, message: "timeout" })).toMatchObject({ code: "timeout" });
  });

  it("tells a word it does not know as failed", () => {
    for (const said of ["surprise", "cancelled", { code: 1, message: "surprise" }, {}]) {
      expect(thrownBy(said)).toBeInstanceOf(BridgeRefusal);
      expect(thrownBy(said)).toMatchObject({ code: "failed" });
    }
  });

  it("does not take a name every object has for a word", () => {
    for (const word of ["toString", "constructor", "__proto__"]) {
      expect(thrownBy(word)).toMatchObject({ code: "failed" });
    }
  });

  it("keeps every word Tisty says as it is, bare or numbered", () => {
    for (const [word, code] of Object.entries(NUMBERS)) {
      expect(thrownBy(word), word).toMatchObject({ code: word });
      expect(thrownBy({ code, message: word }), word).toMatchObject({ code: word });
    }
  });

  it("keeps the data Rust sends with a word, and adds none when it sends none", () => {
    const data = { field: "id" };
    expect(thrownBy({ code: -32602, message: "invalid", data })).toMatchObject({ data });
    expect(thrownBy({ code: -32602, message: "invalid" })).toHaveProperty("data", undefined);
  });
});
