import type { Lacks } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginStanding: vi.fn(),
}));

import { pluginCall, pluginStanding } from "../api/plugins";
import { t } from "../locales";
import { BridgeRefusal, type Methods, openBridge, type Wiring } from "../plugins/bridge";
import { reads } from "../plugins/methods";
import { asksPermissions, CHECK_METHOD } from "../plugins/permissions";

const call = vi.mocked(pluginCall);
const standing = vi.mocked(pluginStanding);
const open: MessagePort[] = [];

const FOLDERS: Lacks = { by: "system", permission: "folders", ask: "now" };

function heard(wiring: Wiring, method: string, args: unknown = {}): Promise<unknown> {
  const channel = new MessageChannel();
  open.push(channel.port1, channel.port2);
  openBridge(channel.port1, wiring);
  return new Promise((done) => {
    channel.port2.onmessage = (event) => done(event.data);
    channel.port2.postMessage({ kind: "call", id: 1, method, args: JSON.stringify(args) });
  });
}

const wired = (methods: Methods, granted: readonly string[], off?: readonly string[]): Wiring => ({
  methods,
  grants: new Map(granted.map((permission) => [permission, { permission }])),
  off,
});

const inWindow: Methods = { "sync.round": { permission: "sync.round", run: async () => null } };

beforeEach(() => {
  call.mockReset();
  standing.mockReset();
});

afterEach(() => {
  for (const one of open.splice(0)) one.close();
});

describe("a call refused for a permission", () => {
  it.each([
    [["linked.read"], "settings"],
    [undefined, "never"],
  ] as const)("says the person did not give it, and %j can still give it: %s", async (off, ask) => {
    expect(await heard(wired(reads("p"), [], off), "linked.read")).toEqual({
      kind: "reply",
      id: 1,
      ok: false,
      error: "denied",
      lacks: { by: "person", permission: "linked.read", ask },
      said: expect.any(String),
    });
    expect(call).not.toHaveBeenCalled();
  });

  it("carries to the frame what Rust says is lacking", async () => {
    call.mockRejectedValue({ code: "barred", lacks: FOLDERS });
    expect(await heard(wired(reads("p"), ["linked.read"]), "linked.list")).toMatchObject({
      ok: false,
      error: "barred",
      lacks: FOLDERS,
    });
  });

  it("tells a thing this system does not have from an empty list", async () => {
    const lacks: Lacks = { by: "nowhere", permission: "platform.wsl", ask: "never" };
    call.mockRejectedValue({ code: "absent", lacks });
    expect(await heard(wired(reads("p"), ["platform.wsl"]), "platform.wsl.list")).toMatchObject({
      ok: false,
      error: "absent",
      lacks,
    });
  });

  it("says nothing more when it is the thing asked for that is out of reach", async () => {
    call.mockRejectedValue("denied");
    expect(await heard(wired(reads("p"), ["docs.read"]), "docs.read", { id: "x" })).toEqual({
      kind: "reply",
      id: 1,
      ok: false,
      error: "denied",
      said: t("pluginSaidDenied"),
    });
  });

  it.each([[{ code: "boom", lacks: FOLDERS }], [{}], [null]])(
    "takes %j, which Rust never says, for a failure",
    async (error) => {
      call.mockRejectedValue(error);
      const said = await heard(wired(reads("p"), ["linked.read"]), "linked.list");
      expect(said).toEqual({
        kind: "reply",
        id: 1,
        ok: false,
        error: "failed",
        said: t("pluginSaidFailed"),
      });
    },
  );
});

describe("permissions.check", () => {
  const asked = (args: unknown, granted: readonly string[] = [], off?: readonly string[]) =>
    asksPermissions("p", wired({ ...reads("p"), ...inWindow }, granted, off))[CHECK_METHOD].run(
      args,
    );

  it("needs no permission", async () => {
    standing.mockResolvedValue(null);
    const methods = asksPermissions("p", wired(reads("p"), []));
    expect(await heard(wired(methods, []), CHECK_METHOD, { method: "tasks.list" })).toMatchObject({
      ok: true,
      value: JSON.stringify({ lacks: null }),
    });
  });

  it("gives back what Rust says of the method and the file", async () => {
    standing.mockResolvedValue(FOLDERS);
    const path = "{home}/Documents/notes/a.md";
    expect(await asked({ method: "linked.read", path }, ["linked.read"])).toEqual({
      lacks: FOLDERS,
    });
    expect(standing).toHaveBeenCalledWith("p", "linked.read", path);
    expect(call).not.toHaveBeenCalled();
  });

  it("answers for the methods only the window knows", async () => {
    standing.mockRejectedValue("unknown");
    expect(await asked({ method: "sync.round" }, ["sync.round"])).toEqual({ lacks: null });
    expect(await asked({ method: "sync.round" }, [], ["sync.round"])).toEqual({
      lacks: { by: "person", permission: "sync.round", ask: "settings" },
    });
  });

  it.each(["nothing.such", "constructor"])("does not know %s", async (method) => {
    standing.mockRejectedValue("unknown");
    await expect(asked({ method })).rejects.toEqual(new BridgeRefusal("unknown"));
  });

  it.each([
    [null],
    [{}],
    [{ method: 1 }],
    [{ method: "x", path: 1 }],
    [{ method: "x".repeat(1001) }],
  ])("refuses %j as invalid without asking Rust", async (args) => {
    await expect(asked(args)).rejects.toMatchObject({ code: "invalid" });
    expect(standing).not.toHaveBeenCalled();
  });

  it("passes on Rust's refusal of a file the person did not approve", async () => {
    standing.mockRejectedValue("unapproved");
    await expect(asked({ method: "linked.read", path: "{home}/x" })).rejects.toMatchObject({
      code: "unapproved",
    });
  });
});
