import { describe, expect, it, vi } from "vitest";
import { type Bridge, BridgeRefusal } from "../plugins/bridge";
import {
  deleteThrough,
  liveThrough,
  type Parcel,
  type Provider,
  renewThrough,
  SHARE_METHODS,
  SHARE_WITHIN_MS,
  type SharePass,
  ShareRefusal,
  shareThrough,
} from "../plugins/sharing";

const pass: SharePass = { id: "sender-plugin", hosts: ["a.example.com"] };
const parcel: Parcel = { doc: "a.md", title: "A", text: "hello" };

function providerSaying(reply: unknown, id = "sender-plugin") {
  const call = vi.fn(async (_method: string, _args?: unknown) => reply);
  const bridge: Bridge = {
    call,
    stop: vi.fn(),
    stopped: false,
    heard: true,
    usedAt: Number.NEGATIVE_INFINITY,
  };
  const provider: Provider = { id, bridge };
  return { provider, call };
}

function providerRefusing(message: string, data?: unknown) {
  const { provider, call } = providerSaying(null);
  const theirs = data === undefined ? { message } : { message, data };
  call.mockRejectedValue(new BridgeRefusal("failed", { theirs }));
  return provider;
}

async function refusalOf(run: Promise<unknown>) {
  try {
    await run;
  } catch (error) {
    expect(error).toBeInstanceOf(ShareRefusal);
    return error as ShareRefusal;
  }
  throw new Error("it was not refused");
}

const calls: [string, (p: Provider, s: SharePass) => Promise<unknown>][] = [
  ["create", (p, s) => shareThrough(p, s, parcel)],
  ["renew", (p, s) => renewThrough(p, s, "s1")],
  ["check", (p, s) => liveThrough(p, s, "s1")],
];

describe("sharing through a plugin provider", () => {
  it("a delete reaches a plugin that holds no pass any more", async () => {
    const { provider, call } = providerSaying(null);
    await expect(deleteThrough(provider, "s1")).resolves.toBeUndefined();
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.delete, { share: "s1" }, SHARE_WITHIN_MS);
  });

  it.each(calls)("%s is denied without calling the bridge when the ids differ", async (_n, run) => {
    const { provider, call } = providerSaying({});
    const refusal = await refusalOf(run(provider, { ...pass, id: "other-plugin" }));
    expect(refusal.code).toBe("denied");
    expect(call).not.toHaveBeenCalled();
  });

  it.each(calls)(
    "%s is denied without calling the bridge when no host is approved",
    async (_n, run) => {
      const { provider, call } = providerSaying({});
      const refusal = await refusalOf(run(provider, { ...pass, hosts: [] }));
      expect(refusal.code).toBe("denied");
      expect(call).not.toHaveBeenCalled();
    },
  );

  it("a good create returns the share id and the link and passes the parcel to the bridge", async () => {
    const { provider, call } = providerSaying({
      share: "s1",
      link: "https://a.example.com/s/s1",
    });
    expect(await shareThrough(provider, pass, parcel)).toEqual({
      share: "s1",
      link: "https://a.example.com/s/s1",
    });
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.create, parcel, SHARE_WITHIN_MS);
  });

  it("a good renew returns the new link", async () => {
    const { provider, call } = providerSaying({ link: "https://a.example.com/s/s1" });
    expect(await renewThrough(provider, pass, "s1")).toBe("https://a.example.com/s/s1");
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.renew, { share: "s1" }, SHARE_WITHIN_MS);
  });

  it("a good delete resolves and asks the bridge to delete that share", async () => {
    const { provider, call } = providerSaying(null);
    await expect(deleteThrough(provider, "s1")).resolves.toBeUndefined();
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.delete, { share: "s1" }, SHARE_WITHIN_MS);
  });

  it("a good check returns whether the share is live", async () => {
    expect(await liveThrough(providerSaying({ live: true }).provider, pass, "s1")).toBe(true);
    expect(await liveThrough(providerSaying({ live: false }).provider, pass, "s1")).toBe(false);
  });

  it("a check that does not say live as a boolean is garbled", async () => {
    const refusal = await refusalOf(
      liveThrough(providerSaying({ live: "yes" }).provider, pass, "s1"),
    );
    expect(refusal.code).toBe("garbled");
  });

  it.each([
    ["an unapproved host", "https://evil.example.org/s/s1"],
    ["a lookalike subdomain", "https://a.example.com.evil.org/s/s1"],
    ["a subdomain of the approved host", "https://x.a.example.com/s/s1"],
    ["plain http", "http://a.example.com/s/s1"],
    ["a port", "https://a.example.com:8443/s/s1"],
    ["a user", "https://user@a.example.com/s/s1"],
    ["a user and password", "https://user:pw@a.example.com/s/s1"],
    ["another scheme", "ftp://a.example.com/s/s1"],
    ["not an address", "not a link"],
    ["a link too long", `https://a.example.com/${"x".repeat(2100)}`],
  ])("a link on %s is refused as garbled", async (_why, link) => {
    const sent = await refusalOf(
      shareThrough(providerSaying({ share: "s1", link }).provider, pass, parcel),
    );
    expect(sent.code).toBe("garbled");
    const renewed = await refusalOf(renewThrough(providerSaying({ link }).provider, pass, "s1"));
    expect(renewed.code).toBe("garbled");
  });

  it.each([
    ["a number", 7],
    ["an empty string", ""],
    ["missing", undefined],
    ["too long", "x".repeat(201)],
  ])("a share id that is %s is refused as garbled", async (_why, share) => {
    const reply = { share, link: "https://a.example.com/s/s1" };
    const refusal = await refusalOf(shareThrough(providerSaying(reply).provider, pass, parcel));
    expect(refusal.code).toBe("garbled");
  });

  it("a missing link is refused as garbled", async () => {
    const refusal = await refusalOf(
      shareThrough(providerSaying({ share: "s1" }).provider, pass, parcel),
    );
    expect(refusal.code).toBe("garbled");
  });

  it.each([null, "ok", 3, [], undefined])(
    "a reply that is not an object (%j) is garbled",
    async (reply) => {
      const refusal = await refusalOf(shareThrough(providerSaying(reply).provider, pass, parcel));
      expect(refusal.code).toBe("garbled");
    },
  );

  it("a delete answered with anything but nothing is garbled, as the share may still be there", async () => {
    for (const reply of [{}, { refused: "off" }, "ok", undefined]) {
      const refusal = await refusalOf(deleteThrough(providerSaying(reply).provider, "s1"));
      expect(refusal.code).toBe("garbled");
    }
  });

  it.each([
    ["too-big", undefined, "too-big"],
    ["busy", {}, "busy"],
    ["absent", {}, "absent"],
    ["full", { kind: "full" }, "full"],
    ["full", { kind: "quota" }, "quota"],
    ["full", { kind: "else" }, "full"],
    ["full", undefined, "full"],
    ["busy", { kind: "quota" }, "busy"],
  ])("what a plugin refuses with %s and %j is told as such", async (message, data, code) => {
    const refusal = await refusalOf(shareThrough(providerRefusing(message, data), pass, parcel));
    expect(refusal.code).toBe(code);
    expect(refusal.untilAt).toBeUndefined();
  });

  it("a refusal says when to try again, when that is an instant", async () => {
    const untilAt = "2026-12-21T18:08:00Z";
    for (const [message, data] of [
      ["busy", { untilAt }],
      ["absent", { untilAt }],
      ["full", { kind: "quota", untilAt }],
    ] as const) {
      const refusal = await refusalOf(renewThrough(providerRefusing(message, data), pass, "s1"));
      expect(refusal.untilAt, message).toBe(untilAt);
    }
    for (const bad of [1_800_000_000, "soon", "2026-12-21", "2026-99-21T18:08:00Z", null, {}]) {
      const refusal = await refusalOf(
        renewThrough(providerRefusing("busy", { untilAt: bad }), pass, "s1"),
      );
      expect(refusal.untilAt, JSON.stringify(bad)).toBeUndefined();
    }
  });

  it.each(["boom", "denied", "quota", "tooBig", "constructor", "failed", ""])(
    "a refusal the plugin has no right to say (%j) is garbled",
    async (message) => {
      const refusal = await refusalOf(
        renewThrough(providerRefusing(message, { untilAt: "2026-12-21T18:08:00Z" }), pass, "s1"),
      );
      expect(refusal.code).toBe("garbled");
      expect(refusal.untilAt).toBeUndefined();
    },
  );

  it("a refusal of Tisty's own bridge is no word of the plugin's", async () => {
    const { provider, call } = providerSaying(null);
    call.mockRejectedValue(new BridgeRefusal("busy"));
    await expect(shareThrough(provider, pass, parcel)).rejects.toBeInstanceOf(BridgeRefusal);
  });

  it("an error from the bridge itself is not turned into a share", async () => {
    const { provider, call } = providerSaying({});
    call.mockRejectedValueOnce(new Error("bridge down"));
    await expect(shareThrough(provider, pass, parcel)).rejects.toThrow("bridge down");
  });
});
