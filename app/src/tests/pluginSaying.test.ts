import type { Refusal } from "tisty-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt, fill, t } from "../locales";
import { type Method, openBridge } from "../plugins/bridge";
import { refusalOf, refused } from "../plugins/methods";
import { nameless, notWritten, wordsOf } from "../plugins/saying";

const EVERY = [
  "unknown",
  "denied",
  "invalid",
  "timeout",
  "busy",
  "full",
  "agents-off",
  "not-running",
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
  "locked",
  "malformed",
  "unreadable",
] as const satisfies readonly Refusal[];

const answered = async (method: Method["run"], granted = ["docs.read"]) => {
  const { port1, port2 } = new MessageChannel();
  const heard = new Promise<{ error: { data: { said: string } } }>((done) => {
    port2.onmessage = ({ data }) => done(JSON.parse(data));
  });
  const bridge = openBridge(port1, {
    methods: { "docs.read": { permission: "docs.read", run: method } },
    grants: new Map(granted.map((permission) => [permission, { permission }])),
  });
  port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "docs.read" }));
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
  it.each(["en", "es", "fr"])("promise no retry that nobody makes, in %s", (locale) => {
    adopt(locale);
    const held = { code: "documentHeldOpen" };
    expect(notWritten(held)).toBe(t("pluginSaidHeld"));
    expect(wordsOf("busy", undefined, held)).toBe(t("pluginSaidHeld"));
    expect(t("pluginSaidHeld")).not.toBe(t("documentHeldOpen"));
    expect(notWritten({ code: "documentMoved" })).not.toBe(t("pluginSaidHeld"));
  });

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

  it("says who silenced the notices, never a permission nor a folder", () => {
    const lacks = { permission: "notifications", ask: "settings" } as const;
    expect(wordsOf("denied", { ...lacks, by: "person" })).toBe(t("pluginSaidSilenced"));
    expect(wordsOf("barred", { ...lacks, by: "system" })).toBe(t("pluginSaidNoticesOff"));
  });

  it("says what Tisty itself would when Rust tells why", () => {
    const { code, reason } = refusalOf({
      code: 13,
      message: "behind",
      reason: { code: "writesBehind", name: "Laptop" },
    });
    expect(code).toBe("behind");
    expect(wordsOf(code, undefined, reason)).toBe(fill("writesBehind", "Laptop"));
  });

  it("falls back on the code for a reason this window has no words for", () => {
    expect(wordsOf("failed", undefined, { code: "someday", name: "C:\\secret" })).toBe(
      t("pluginSaidFailed"),
    );
  });

  it("goes in the answer beside the code, and the reason itself stays here", async () => {
    const said = await answered(async () =>
      refused({ code: 8, message: "missing", reason: { code: "docComing" } }),
    );
    expect(said).toEqual({
      jsonrpc: "2.0",
      id: 1,
      error: { code: 8, message: "missing", data: { said: t("docComing") } },
    });
  });

  it("goes too with what the window turns away before running anything", async () => {
    const run = vi.fn();
    const said = await answered(run, []);
    expect(said.error.data.said).toBe(fill("pluginSaidUnasked", t("pluginCanDocsRead")));
    expect(run).not.toHaveBeenCalled();
  });

  it("passes on a refusal of the window's own only when it names nothing", () => {
    expect(nameless({ code: "blockDenied" })).toEqual({ code: "blockDenied" });
    expect(nameless({ code: "documentMoved", name: "My plans" })).toBeUndefined();
    for (const odd of [null, undefined, "failed", 7, new Error("no")])
      expect(nameless(odd)).toBeUndefined();
  });
});

describe("the words of a lack no permission gives", () => {
  const lacks = (permission: string, ask: "now" | "never") =>
    wordsOf("denied", { by: "person", permission, ask });

  it.each(["en", "es", "fr"])("asks for the press, and names no permission, in %s", (locale) => {
    adopt(locale);
    expect(lacks("gesture", "now")).toBe(t("pluginSaidGesture"));
    expect(lacks("hosts", "never")).toBe(t("pluginSaidHosts"));
    expect(t("pluginSaidGesture")).not.toBe(t("pluginSaidHosts"));
  });
});
