import { beforeEach, describe, expect, it, vi } from "vitest";
import { offered, offeredHere } from "../agentsOffered";
import { joinedSaid, turnOnAgents } from "../agentsWelcome";
import type { Wired } from "../core";
import { adopt, t } from "../locales";
import { skillsFor, wiredOne } from "./knownFor";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const world = {
  seen: [] as Wired[],
  door: { on: false } as { on: boolean },
  skills: null as unknown,
};

type Override = (args: Record<string, unknown>) => Promise<unknown>;

const cursor = () =>
  wiredOne("cursor", {
    name: "Cursor",
    hooks: { on: false, at: "/home/someone/.cursor/hooks.json" },
  });

const codex = () =>
  wiredOne("codex", {
    name: "Codex",
    hooks: { on: false, at: "/home/someone/.codex/hooks.json" },
  });

const goose = () => wiredOne("goose", { name: "Goose" });

const answering = (seen: Wired[], more: Record<string, Override> = {}) => {
  world.seen = seen;
  ipc.answer = (cmd, args) => {
    if (cmd in more) return more[cmd](args);
    switch (cmd) {
      case "agent":
        return Promise.resolve(world.door);
      case "agent_turn":
        world.door = { on: Boolean(args.on) };
        return Promise.resolve(world.door);
      case "wiring":
        return Promise.resolve(world.seen);
      case "wire":
        world.seen = world.seen.map((one) => (one.id === args.id ? { ...one, wired: true } : one));
        return Promise.resolve(world.seen);
      case "hook":
        return Promise.resolve(world.seen);
      case "agents_tisty_skills":
        return Promise.resolve(world.skills);
      case "agents_tisty_skills_take":
        return Promise.resolve({ ...(world.skills as object), on: true });
      default:
        return Promise.resolve(null);
    }
  };
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  world.door = { on: false };
  world.skills = null;
  window.localStorage.clear();
  offeredHere.put([]);
});

describe("turning on the agents of a new computer", () => {
  it("opens the door when it is closed, before wiring anything", async () => {
    answering([goose()]);
    await turnOnAgents();
    expect(sent("agent_turn")).toHaveLength(1);
    expect(sent("agent_turn")[0].args).toEqual({ on: true });
    const order = ipc.calls.map((one) => one.cmd);
    expect(order.indexOf("agent_turn")).toBeLessThan(order.indexOf("wire"));
  });

  it("leaves the door as it is when it is already open", async () => {
    world.door = { on: true };
    answering([goose()]);
    await turnOnAgents();
    expect(sent("agent_turn")).toHaveLength(0);
    expect(sent("wire")).toHaveLength(1);
  });

  it("answers nothing when there are no agents, though it opens the door", async () => {
    answering([]);
    expect(await turnOnAgents()).toEqual([]);
    expect(sent("agent_turn")).toHaveLength(1);
    expect(sent("wire")).toHaveLength(0);
  });

  it("answers nothing for agents that are not ready", async () => {
    answering([
      wiredOne("a", { wired: true }),
      wiredOne("b", { astray: true }),
      wiredOne("c", { apart: true }),
      wiredOne("d", { unread: true }),
      wiredOne("e", { byHand: true }),
      wiredOne("f", { maybe: true }),
      wiredOne("g", { place: "Ubuntu" }),
    ]);
    expect(await turnOnAgents()).toEqual([]);
    expect(sent("wire")).toHaveLength(0);
  });

  it("wires every ready local agent and says each is connected", async () => {
    answering([goose(), wiredOne("zed", { name: "Zed" })]);
    const lines = await turnOnAgents();
    expect(sent("wire").map((one) => one.args.id)).toEqual(["goose", "zed"]);
    expect(lines).toEqual([
      { name: "Goose", said: t("welcomeAgentsOn"), warn: false },
      { name: "Zed", said: t("welcomeAgentsOn"), warn: false },
    ]);
  });

  it("marks the connected agents as offered", async () => {
    answering([goose()]);
    await turnOnAgents();
    expect(offered()).toContain("goose");
  });

  it("adds the hooks of the agents that take them", async () => {
    answering([cursor(), goose()]);
    const lines = await turnOnAgents();
    expect(sent("hook").map((one) => one.args.id)).toEqual(["cursor"]);
    expect(lines.map((one) => one.name)).toEqual(["Cursor", "Goose"]);
    expect(lines[0].said).toBe(t("welcomeAgentsOn"));
    expect(lines[0].warn).toBe(false);
  });

  it("turns Tisty's skills on once when there are skills to teach", async () => {
    const landing = [
      {
        assistant: "cursor",
        at: "/s/skills/tisty/SKILL.md",
        standing: "write",
        readers: ["cursor"],
      },
    ];
    world.skills = skillsFor({ on: false, landing });
    answering([goose(), cursor()]);
    await turnOnAgents();
    expect(sent("agents_tisty_skills_take")).toHaveLength(1);
    expect(sent("agents_tisty_skills_take")[0].args).toEqual({ on: true });
  });

  it("leaves the skills alone when they are already on or cannot be read", async () => {
    world.skills = skillsFor({ on: true });
    answering([goose()]);
    await turnOnAgents();
    expect(sent("agents_tisty_skills_take")).toHaveLength(0);

    ipc.calls = [];
    answering([goose()], { agents_tisty_skills: () => Promise.reject("unreadable") });
    await turnOnAgents();
    expect(sent("agents_tisty_skills_take")).toHaveLength(0);
  });

  it("says to approve Codex's hooks with /hooks, as a warning", async () => {
    answering([codex()]);
    const lines = await turnOnAgents();
    expect(lines).toEqual([{ name: "Codex", said: t("welcomeAgentsTrust"), warn: true }]);
  });

  it("says why an agent could not be connected, and goes on with the rest", async () => {
    answering([goose(), wiredOne("zed", { name: "Zed" })], {
      wire: (args) =>
        args.id === "goose"
          ? Promise.reject({ code: "cannotWrite", name: "disk full" })
          : Promise.resolve([wiredOne("zed", { name: "Zed", wired: true })]),
    });
    const lines = await turnOnAgents();
    expect(sent("wire").map((one) => one.args.id)).toEqual(["goose", "zed"]);
    expect(lines.map((one) => one.name)).toEqual(["Zed", "Goose"]);
    expect(lines[0].warn).toBe(false);
    expect(lines[1].warn).toBe(true);
    expect(lines[1].said.length).toBeGreaterThan(0);
  });

  it("returns only the failures when none could be connected, adding nothing", async () => {
    answering([goose()], {
      wire: () => Promise.reject({ code: "cannotWrite", name: "disk full" }),
    });
    const lines = await turnOnAgents();
    expect(lines).toHaveLength(1);
    expect(lines[0].warn).toBe(true);
    expect(sent("hook")).toHaveLength(0);
    expect(sent("agents_tisty_skills")).toHaveLength(0);
    expect(offered()).not.toContain("goose");
  });

  it("does not write the hooks of an agent the plugin already serves", async () => {
    const plugged = wiredOne("claude-code", {
      name: "Claude Code",
      wired: true,
      hooks: { on: false, at: "/c/settings.json", plugged: true },
    });
    const bare = wiredOne("claude-code", { name: "Claude Code" });
    let looks = 0;
    answering([bare], {
      wire: () => Promise.resolve([plugged]),
      wiring: () => Promise.resolve(++looks === 1 ? [bare] : [plugged]),
    });
    const lines = await turnOnAgents();
    expect(sent("hook")).toHaveLength(0);
    expect(lines).toHaveLength(1);
    expect(lines[0].warn).toBe(false);
  });

  it("is said in Spanish too", async () => {
    adopt("es");
    answering([goose()]);
    const lines = await turnOnAgents();
    expect(lines[0].said).toBe("conectado con Tisty");
  });
});

describe("what is said of one agent", () => {
  const one = wiredOne("cursor", { name: "Cursor" });

  it("says connected when nothing else was done", () => {
    expect(joinedSaid(one, undefined)).toEqual({
      name: "Cursor",
      said: t("welcomeAgentsOn"),
      warn: false,
    });
  });

  it("says what was done when the plugin brought the hooks", () => {
    const said = joinedSaid(one, { id: "cursor", name: "Cursor", done: "plugin brings them" });
    expect(said.said).toBe("connected; plugin brings them");
    expect(said.warn).toBe(false);
  });

  it("says connected for hooks it wrote", () => {
    expect(joinedSaid(one, { id: "cursor", name: "Cursor", done: "x", wrote: true }).said).toBe(
      t("welcomeAgentsOn"),
    );
  });

  it("warns to approve in Codex when it wrote hooks", () => {
    const said = joinedSaid(wiredOne("codex", { name: "Codex" }), {
      id: "codex",
      name: "Codex",
      done: "x",
      wrote: true,
    });
    expect(said).toEqual({ name: "Codex", said: t("welcomeAgentsTrust"), warn: true });
  });

  it("warns with the failure when something failed", () => {
    const said = joinedSaid(one, {
      id: "cursor",
      name: "Cursor",
      failed: [{ what: "hooks", why: "disk full" }, { why: "no folder" }],
    });
    expect(said).toEqual({ name: "Cursor", said: "hooks: disk full no folder", warn: true });
  });
});
