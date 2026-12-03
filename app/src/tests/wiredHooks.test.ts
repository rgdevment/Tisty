import { describe, expect, it } from "vitest";
import {
  hooksRunning,
  joinedHere,
  missesNewest,
  needOf,
  trustedByHand,
  waitsApproval,
} from "../wiredHooks";
import { wiredOne } from "./knownFor";

const at = "/h/hooks.json";
const agent = (id: string, hooks: Record<string, unknown> | null, more = {}) =>
  wiredOne(id, { wired: true, hooks: hooks ? { on: true, at, ...hooks } : undefined, ...more });
const broken = { stray: [{ said: "/old", gone: true }] };

describe("trustedByHand", () => {
  it("knows Codex by the end of its id", () => {
    expect(trustedByHand(wiredOne("codex"))).toBe(true);
    expect(trustedByHand(wiredOne("wsl:Ubuntu:codex"))).toBe(true);
    expect(trustedByHand(wiredOne("codex-extra"))).toBe(false);
  });
});

describe("joinedHere and hooksRunning", () => {
  it("is joined when wired or by plugin, and not astray", () => {
    expect(joinedHere(wiredOne("a", { wired: true }))).toBe(true);
    expect(joinedHere(wiredOne("a", { byPlugin: true }))).toBe(true);
    expect(joinedHere(wiredOne("a", { wired: true, astray: true }))).toBe(false);
    expect(joinedHere(wiredOne("a"))).toBe(false);
  });

  it("runs when read and on or plugged", () => {
    expect(hooksRunning(agent("a", {}))).toBe(true);
    expect(hooksRunning(agent("a", { on: false, plugged: true }))).toBe(true);
    expect(hooksRunning(agent("a", { on: false }))).toBe(false);
    expect(hooksRunning(agent("a", { unread: true }))).toBe(false);
    expect(hooksRunning(agent("a", null))).toBe(false);
  });
});

describe("missesNewest", () => {
  it("needs hooks on, lacking, not plugged, not apart, no stray, and joined", () => {
    expect(missesNewest(agent("a", { lacksBefore: true }))).toBe(true);
    expect(missesNewest(agent("a", {}))).toBe(false);
    expect(missesNewest(agent("a", { on: false, lacksBefore: true }))).toBe(false);
    expect(missesNewest(agent("a", { lacksBefore: true, plugged: true }))).toBe(false);
    expect(missesNewest(agent("a", { lacksBefore: true, apart: true }))).toBe(false);
    expect(missesNewest(agent("a", { lacksBefore: true, ...broken }))).toBe(false);
    expect(missesNewest(agent("a", { lacksBefore: true }, { wired: false }))).toBe(false);
  });
});

describe("waitsApproval", () => {
  it("is Codex with its hooks on that never ran", () => {
    expect(waitsApproval(agent("codex", {}))).toBe(true);
  });

  it("is not once they ran", () => {
    expect(waitsApproval(agent("codex", { ran: "2026-11-20T10:00:00Z" }))).toBe(false);
  });

  it("is not for the plugin's hooks, off hooks, broken hooks, other agents or an unjoined Codex", () => {
    expect(waitsApproval(agent("codex", { on: false, plugged: true }))).toBe(false);
    expect(waitsApproval(agent("codex", { on: false }))).toBe(false);
    expect(waitsApproval(agent("codex", broken))).toBe(false);
    expect(waitsApproval(agent("claude-code", {}))).toBe(false);
    expect(waitsApproval(agent("codex", {}, { wired: false }))).toBe(false);
  });
});

describe("needOf", () => {
  it("is nothing for a healthy agent, with or without hooks", () => {
    expect(needOf(agent("claude-code", {}))).toBeUndefined();
    expect(needOf(agent("claude-code", null))).toBeUndefined();
  });

  it("names each need", () => {
    expect(needOf(agent("a", {}, { astray: true }))).toBe("astray");
    expect(needOf(agent("a", null, { byPlugin: true }))).toBe("twoServers");
    expect(needOf(agent("a", { plugged: true }))).toBe("hooksTwice");
    expect(needOf(agent("a", broken))).toBe("hooksStray");
    expect(needOf(agent("a", { lacksBefore: true }))).toBe("hooksNewest");
    expect(needOf(agent("codex", {}))).toBe("approve");
  });

  it("keeps the order: astray, two servers, twice, stray, newest, approve", () => {
    const all = { plugged: true, lacksBefore: true, ...broken };
    expect(needOf(agent("codex", all, { astray: true, byPlugin: true }))).toBe("astray");
    expect(needOf(agent("codex", all, { byPlugin: true }))).toBe("twoServers");
    expect(needOf(agent("codex", all))).toBe("hooksTwice");
    expect(needOf(agent("codex", { lacksBefore: true, ...broken }))).toBe("hooksStray");
    expect(needOf(agent("codex", { lacksBefore: true }))).toBe("hooksNewest");
    expect(needOf(agent("codex", {}))).toBe("approve");
  });

  it("says the hooks are left when the agent is not connected and Tisty's hooks are on", () => {
    expect(needOf(agent("a", {}, { wired: false }))).toBe("hooksLeft");
  });

  it("does not say left for an agent set up apart, connected by plugin, or with plugged, apart or broken hooks", () => {
    expect(needOf(agent("a", {}, { wired: false, apart: true }))).toBeUndefined();
    expect(needOf(agent("a", {}, { wired: false, byPlugin: true }))).toBeUndefined();
    expect(needOf(agent("a", { on: false, plugged: true }, { wired: false }))).toBeUndefined();
    expect(needOf(agent("a", { apart: true }, { wired: false }))).toBeUndefined();
    expect(needOf(agent("a", { on: false }, { wired: false }))).toBeUndefined();
    expect(needOf(agent("a", null, { wired: false }))).toBeUndefined();
  });

  it("puts left after twice and stray and before newest and approve", () => {
    expect(needOf(agent("a", { plugged: true }, { wired: false }))).toBe("hooksTwice");
    expect(needOf(agent("a", broken, { wired: false }))).toBe("hooksStray");
    expect(needOf(agent("codex", { lacksBefore: true }, { wired: false }))).toBe("hooksLeft");
    expect(needOf(agent("codex", {}, { wired: false }))).toBe("hooksLeft");
    expect(needOf(agent("a", {}, { wired: false, astray: true }))).toBe("astray");
  });

  it("does not say two servers for an agent only the plugin connects", () => {
    expect(needOf(agent("a", null, { wired: false, byPlugin: true }))).toBeUndefined();
  });

  it("asks nothing of a Copilot home that is reached through a link", () => {
    const hooks = { lacksBefore: true };
    expect(needOf(agent("copilot@work", hooks, { linked: "sharesUsual" }))).toBeUndefined();
    expect(needOf(agent("copilot@work", hooks, { linked: "away", astray: true }))).toBeUndefined();
    expect(needOf(agent("copilot@work", {}, { linked: "away", wired: false }))).toBeUndefined();
    expect(needOf(agent("copilot@work", broken, { linked: "away" }))).toBeUndefined();
    expect(needOf(agent("copilot@work", {}, { linked: null, wired: false }))).toBe("hooksLeft");
  });
});
