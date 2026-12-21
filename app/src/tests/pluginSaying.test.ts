import type { Refusal } from "tisty-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt, fill, t } from "../locales";
import { type BridgeRefusal, type Method, openBridge } from "../plugins/bridge";
import { refused } from "../plugins/methods";
import { nameless, wordsOf } from "../plugins/saying";

const EVERY = [
  "unknown",
  "denied",
  "invalid",
  "timeout",
  "busy",
  "full",
  "closed",
  "failed",
  "stopped",
  "unapproved",
  "missing",
  "too-big",
  "unfit",
  "changed",
  "behind",
  "barred",
  "absent",
] as const satisfies readonly Refusal[];

const caught = (error: unknown): BridgeRefusal => {
  try {
    return refused(error);
  } catch (why) {
    return why as BridgeRefusal;
  }
};

const answered = async (method: Method["run"], granted = ["docs.read"]) => {
  const { port1, port2 } = new MessageChannel();
  const heard = new Promise<Record<string, unknown>>((done) => {
    port2.onmessage = ({ data }) => done(data);
  });
  const bridge = openBridge(port1, {
    methods: { "docs.read": { permission: "docs.read", run: method } },
    grants: new Map(granted.map((permission) => [permission, { permission }])),
  });
  port2.postMessage({ kind: "call", id: 1, method: "docs.read", args: "null" });
  const said = await heard;
  bridge.stop();
  port2.close();
  return said;
};

afterEach(() => {
  adopt("en");
  vi.restoreAllMocks();
});

describe("the words a refusal leaves with", () => {
  it.each(["en", "es", "fr"])("has its own for every one, in %s", (locale) => {
    adopt(locale);
    const all = EVERY.map((code) => wordsOf(code));
    expect(new Set(all).size).toBe(EVERY.length);
    expect(all.every((said) => said.length > 0 && !said.includes("{{"))).toBe(true);
  });

  it("names the permission missing, and says whether it can be given", () => {
    const lacks = { by: "person", permission: "tasks.read" } as const;
    const can = t("pluginCanTasksRead");
    expect(wordsOf("denied", { ...lacks, ask: "settings" })).toBe(fill("pluginSaidUngiven", can));
    expect(wordsOf("denied", { ...lacks, ask: "never" })).toBe(fill("pluginSaidUnasked", can));
  });

  it("says what Tisty itself would when Rust tells why", () => {
    const { code, why } = caught({
      code: "behind",
      why: { code: "writesBehind", name: "Laptop" },
    });
    expect(code).toBe("behind");
    expect(wordsOf(code, undefined, why)).toBe(fill("writesBehind", "Laptop"));
  });

  it("falls back on the code for a reason this window has no words for", () => {
    expect(wordsOf("failed", undefined, { code: "someday", name: "C:\\secret" })).toBe(
      t("pluginSaidFailed"),
    );
  });

  it("goes in the answer beside the code, and the reason itself stays here", async () => {
    const said = await answered(async () =>
      refused({ code: "missing", why: { code: "docComing" } }),
    );
    expect(said).toEqual({
      kind: "reply",
      id: 1,
      ok: false,
      error: "missing",
      said: t("docComing"),
    });
  });

  it("goes too with what the window turns away before running anything", async () => {
    const run = vi.fn();
    const said = await answered(run, []);
    expect(said.said).toBe(fill("pluginSaidUnasked", t("pluginCanDocsRead")));
    expect(run).not.toHaveBeenCalled();
  });

  it("passes on a refusal of the window's own only when it names nothing", () => {
    expect(nameless({ code: "blockDenied" })).toEqual({ code: "blockDenied" });
    expect(nameless({ code: "documentMoved", name: "My plans" })).toBeUndefined();
    for (const odd of [null, undefined, "failed", 7, new Error("no")])
      expect(nameless(odd)).toBeUndefined();
  });
});
