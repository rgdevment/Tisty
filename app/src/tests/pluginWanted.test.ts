import { beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ kept: null as unknown, did: [] as string[] }));
vi.mock("../api/pluginKeeping", async (real) => ({
  ...(await real<typeof import("../api/pluginKeeping")>()),
  pluginKept: async () => {
    if (!asked.kept) throw new Error("unread");
    return asked.kept;
  },
  pluginTurnOn: async (id: string) => void asked.did.push(`on ${id}`),
}));
vi.mock("../plugins/health", async (real) => ({
  ...(await real<typeof import("../plugins/health")>()),
  reopened: async () => void asked.did.push("reopened"),
}));

import { backAgain } from "../plugins/whereabouts";

const row = (over: Record<string, unknown>) => ({
  id: "ideas",
  standing: "ready",
  stopped: false,
  ...over,
});

beforeEach(() => {
  asked.kept = null;
  asked.did = [];
});

describe("a plugin the capture waits for", () => {
  it("is turned on again when it had stopped, and opened with the rest", async () => {
    asked.kept = { row: row({ stopped: true }), paused: null };
    await backAgain("ideas");

    expect(asked.did).toEqual(["on ideas", "reopened"]);
  });

  it("is never turned on when the person turned it off", async () => {
    asked.kept = { row: row({ turnedOff: true }), paused: null };
    await backAgain("ideas");

    expect(asked.did).toEqual(["reopened"]);
  });

  it("is still tried when nothing of it can be read", async () => {
    await backAgain("ideas");

    expect(asked.did).toEqual(["reopened"]);
  });
});
