import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { docCard, folder, hook, hookLook, look, meter, row, state } from "./made";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  hear: vi.fn(),
  call: vi.fn(),
  callForYes: vi.fn(),
}));
vi.mock("../src/bridge", () => ({ ...bridge, Refused: class Refused extends Error {} }));

type Args = Record<string, unknown>;

const warning = { slow: true, unchecked: 0, most: null, lastAt: null };

let calls: { method: string; args: Args }[];
let permissions: string[];
let made: string | null;
let held: Promise<unknown> | null;
let broken: boolean;

const asked = (method: string) => calls.filter((one) => one.method === method);
const shown = () => asked("tree.show").length;
const rest = (ms = 1_000) => vi.advanceTimersByTimeAsync(ms);
const heard = (method: string) =>
  bridge.hear.mock.calls.find(([one]) => one === method)?.[1] as (said: unknown) => unknown;

const answer = async (method: string, args: Args) => {
  calls.push({ method, args });
  if (method === "agents.check") {
    await held;
    if (broken) throw new Error("agents-off");
    return state({ home: "mine" });
  }
  if (method === "agents.list") return { items: [row("a")], next: null };
  if (method === "agents.getMeters")
    return { hooks: [meter({ doc: "guard", warning })], skills: [], countsSkills: true };
  if (method === "agents.listHooks") return { items: [hook("guard")], next: null };
  if (method === "agents.getHook") return hookLook({ state: "registered" });
  if (method === "docs.listFolders")
    return args.after
      ? { items: [folder("claude", "mine")], next: null }
      : { items: [folder("g", "root", "Global")], next: "f2" };
  if (method === "docs.list")
    return args.after
      ? { items: [docCard("second", "claude")], next: null }
      : {
          items: [
            docCard("first", "mine"),
            docCard("old", "mine", { archived: true }),
            docCard("page", "mine", { pageOf: "first" }),
          ],
          next: "d2",
        };
  return null;
};

beforeEach(() => {
  vi.useFakeTimers();
  vi.resetModules();
  calls = [];
  permissions = ["agents.hooks", "agents.write", "ui.commands"];
  made = "new-doc";
  held = null;
  broken = false;
  for (const one of Object.values(bridge)) one.mockReset();
  bridge.hello.mockImplementation(async () => ({ look: look(), permissions }));
  bridge.call.mockImplementation(answer);
  bridge.callForYes.mockImplementation(async (method: string, args: Args) => {
    calls.push({ method, args });
    return { answer: made ? "done" : "declined", id: made };
  });
});

afterEach(() => {
  vi.useRealTimers();
});

const started = async () => {
  await import("../src/index");
  await rest();
};

describe("what the sidebar is told", () => {
  it("tells how each of many hooks stands, though Tisty runs four calls at once", async () => {
    const names = Array.from({ length: 9 }, (_, at) => `hook-${at}`);
    const { Refused } = await import("../src/bridge");
    let running = 0;
    bridge.call.mockImplementation(async (method: string, args: Args) => {
      if (running === 4) throw new Refused("busy");
      running += 1;
      await new Promise((done) => setTimeout(done, 20));
      running -= 1;
      if (method === "agents.listHooks")
        return { items: names.map((one) => hook(one)), next: null };
      return answer(method, args);
    });
    await started();
    await rest();

    const [drawn] = asked("tree.show");
    const told = JSON.stringify(drawn.args);
    for (const one of names) expect(told).toContain(`"id":"${one}","state":"hook-on"`);
    expect(told).not.toContain("hook-failed");
  });

  it("is asked to show at start, with every page of folders and documents", async () => {
    await started();
    expect(shown()).toBe(1);
    expect(asked("docs.listFolders").map((one) => one.args)).toEqual([{}, { after: "f2" }]);
    expect(asked("docs.list").map((one) => one.args)).toEqual([
      { folder: "root" },
      { folder: "root", after: "d2" },
    ]);
    const [{ args }] = asked("tree.show");
    expect(args.tree).toBe("agents");
    expect(args.rows).toMatchObject([
      {
        kind: "folder",
        id: "g",
        rows: [
          { kind: "section", id: "skills", add: { action: "skill-new" } },
          { kind: "section", id: "rules", add: { action: "rule-new" } },
          {
            kind: "section",
            id: "hooks",
            rows: [{ kind: "doc", id: "guard", state: "hook-warns" }],
          },
          { kind: "tisty", row: "tisty-own" },
        ],
      },
      {
        kind: "folder",
        id: "mine",
        rows: [
          { kind: "section", id: "skills", add: { action: "skill-new-here" } },
          {
            kind: "section",
            id: "rules-memory",
            rows: [
              { kind: "folder", id: "claude" },
              { kind: "doc", id: "first" },
            ],
          },
        ],
      },
    ]);
    expect(JSON.stringify(args.rows)).not.toMatch(/"old"|"page"/);
  });

  it("asks for no hooks and offers nothing without the permissions", async () => {
    permissions = [];
    await started();
    expect(asked("agents.listHooks")).toEqual([]);
    expect(JSON.stringify(asked("tree.show")[0].args)).not.toContain('"add"');
  });

  it("shows again when documents or sync change, and on a new look", async () => {
    await started();
    heard("events.changed")({ kind: "tasks" });
    await rest();
    expect(shown()).toBe(1);
    heard("events.changed")({ kind: "docs" });
    await rest();
    heard("events.changed")({ kind: "sync" });
    await rest();
    expect(shown()).toBe(3);
    heard("look.changed")(look({ language: "es" }));
    await rest();
    expect(shown()).toBe(4);
    expect(JSON.stringify(asked("tree.show")[3].args)).toContain("Todos tus agentes");
  });

  it("runs once more, and only once, for all that was asked while it ran", async () => {
    const { showTree } = await import("../src/tree");
    let free = () => {};
    held = new Promise<void>((done) => {
      free = done;
    });
    void showTree();
    await rest(0);
    void showTree();
    void showTree();
    void showTree();
    free();
    held = null;
    await rest();
    expect(shown()).toBe(2);
  });

  it("is told again when Tisty was busy with something else", async () => {
    const { Refused } = await import("../src/bridge");
    let left = 3;
    bridge.call.mockImplementation(async (method: string, args: Args) => {
      if (method !== "tree.show" || left === 0) return answer(method, args);
      left -= 1;
      throw new Refused("busy");
    });
    await started();
    await rest();
    expect(left).toBe(0);
    expect(shown()).toBe(1);
  });

  it("can be asked again after a reading that failed", async () => {
    const { showTree } = await import("../src/tree");
    broken = true;
    void showTree();
    await rest();
    expect(shown()).toBe(0);
    broken = false;
    void showTree();
    await rest();
    expect(shown()).toBe(1);
  });
});

describe("making something new from the sidebar", () => {
  it.each([
    ["rule-new", "claude", "agents.createRule", { to: "claude" }],
    ["rule-new", null, "agents.createRule", { to: "global" }],
    ["skill-new", null, "agents.createSkill", { everyone: true }],
    ["skill-new-here", null, "agents.createSkill", { everyone: false }],
    ["hook-new", null, "agents.createHook", { kind: "new" }],
  ])("runs %s for %s and opens what was made", async (command, choice, method, args) => {
    await started();
    await heard("command.run")({ command, choice });
    await rest();
    expect(asked(method).map((one) => one.args)).toEqual([args]);
    expect(asked("ui.open").map((one) => one.args)).toEqual([{ kind: "doc", id: "new-doc" }]);
    expect(shown()).toBe(2);
  });

  it("opens nothing when it was declined or the command is not its own", async () => {
    made = null;
    await started();
    await heard("command.run")({ command: "rule-new", choice: "claude" });
    await heard("command.run")({ command: "other" });
    await rest();
    expect(asked("ui.open")).toEqual([]);
  });
});
