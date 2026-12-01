import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import {
  shortLeft,
  skillNameFits,
  skillNew,
  skillPlan,
  skillsShort,
  skillsToAll,
  skillWhom,
  WHOM,
  whomOfLevel,
} from "../skillMaking";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd);
  },
}));

let changes = 0;
const count = () => {
  changes += 1;
};

beforeEach(() => {
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
  changes = 0;
  window.addEventListener(AGENTS_CHANGED, count);
  shortLeft.put([]);
});

describe("the name of a skill", () => {
  it("fits with lowercase letters, digits and inner dashes, from 1 to 64", () => {
    for (const name of ["a", "7", "pdf-forms", "a-b-c", "a".repeat(64)])
      expect(skillNameFits(name), name).toBe(true);
    for (const name of ["", "-a", "a-", "A", "a b", "a_b", "a.b", "ñ", "a".repeat(65)])
      expect(skillNameFits(name), name).toBe(false);
  });
});

describe("for whom a level is", () => {
  it("keeps global and claude, and gives the shared folder to codex, the harness or anything else", () => {
    expect(whomOfLevel("global")).toBe("global");
    expect(whomOfLevel("claude")).toBe("claude");
    expect(whomOfLevel("codex")).toBe("codex");
    expect(whomOfLevel("dsh")).toBe("codex");
    expect(whomOfLevel("gemini")).toBe("codex");
    expect(WHOM).toEqual(["global", "claude", "codex"]);
  });
});

describe("what the skills ask of the app", () => {
  it("asks for the plan without telling the window anything changed", async () => {
    ipc.answer = () =>
      Promise.resolve([{ folder: "~/.claude/skills/x", readers: [], change: "+" }]);
    const rows = await skillPlan("x", "codex", "global");
    expect(rows).toHaveLength(1);
    expect(ipc.calls).toEqual([
      { cmd: "agents_skill_plan", args: { name: "x", from: "codex", to: "global" } },
    ]);
    expect(changes).toBe(0);
  });

  it("makes a skill with its fields, hands back the document and tells the window", async () => {
    ipc.answer = () => Promise.resolve({ id: "d1", title: "x" });
    const made = await skillNew("x", "Does x", "claude", true);
    expect(made).toEqual({ id: "d1", title: "x" });
    expect(ipc.calls[0]).toEqual({
      cmd: "agents_skill_new",
      args: { name: "x", about: "Does x", level: "claude", here: true },
    });
    expect(changes).toBe(1);
  });

  it("changes for whom a skill is and tells the window", async () => {
    await skillWhom("f.md", "global");
    expect(ipc.calls[0]).toEqual({
      cmd: "agents_skill_whom",
      args: { file: "f.md", level: "global" },
    });
    expect(changes).toBe(1);
  });

  it("gives the short skills to all and tells the window", async () => {
    await skillsToAll(["a.md", "b.md"]);
    expect(ipc.calls[0]).toEqual({
      cmd: "agents_skills_to_all",
      args: { files: ["a.md", "b.md"] },
    });
    expect(changes).toBe(1);
  });

  it("does not tell the window when the app refuses", async () => {
    ipc.answer = () => Promise.reject({ code: "agentSkillTaken" });
    await expect(skillNew("x", "d", "global", false)).rejects.toEqual({ code: "agentSkillTaken" });
    await expect(skillWhom("f", "global")).rejects.toBeTruthy();
    await expect(skillsToAll(["f"])).rejects.toBeTruthy();
    expect(changes).toBe(0);
  });

  it("lists the short skills as the app says", async () => {
    ipc.answer = () => Promise.resolve([{ name: "x", file: "f", readers: ["Codex"] }]);
    expect(await skillsShort()).toEqual([{ name: "x", file: "f", readers: ["Codex"] }]);
    expect(ipc.calls[0].cmd).toBe("agents_skills_short");
  });
});

describe("the skills left as they are", () => {
  it("starts empty, keeps what is put", () => {
    expect(shortLeft.current()).toEqual([]);
    shortLeft.put(["a.md"]);
    expect(shortLeft.current()).toEqual(["a.md"]);
  });
});
