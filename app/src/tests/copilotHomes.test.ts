import { beforeEach, describe, expect, it } from "vitest";
import { triggerSaid } from "../hookWords";
import { adopt } from "../locales";
import {
  copilotHomes,
  HOOK_AGENTS,
  type HookTrigger,
  hookAgentKnown,
  hookAgentNamed,
  triggerFits,
  triggerIn,
  withTrigger,
} from "../userHooks";

const HOME = "GitHub Copilot CLI · ~/.copilot-work";
const BY_ID = "GitHub Copilot CLI · copilot@work";

const trigger = (agents: string[], timeout = 10): HookTrigger => ({
  event: "before-tool",
  tools: "shell",
  timeout,
  agents,
});

beforeEach(() => adopt("en"));

describe("hookAgentKnown", () => {
  it("knows every agent of the list and Copilot in another home", () => {
    for (const [id] of HOOK_AGENTS) expect(hookAgentKnown(id)).toBe(true);
    expect(hookAgentKnown("copilot@work")).toBe(true);
    expect(hookAgentKnown("copilot@a-1")).toBe(true);
  });

  it("refuses a home without a suffix, in capitals, with odd letters, or of another agent", () => {
    for (const id of [
      "copilot@",
      "@work",
      "Copilot@work",
      "copilot@Work",
      "copilot@wo_rk",
      "copilot@wo rk",
      "copilot@a@b",
      "codex@work",
      "wsl:Ubuntu:copilot@work",
      "nobody",
      "",
    ]) {
      expect(hookAgentKnown(id), id).toBe(false);
    }
  });
});

describe("copilotHomes", () => {
  const one = (id: string, name = HOME) => ({ id, name });

  it("lists each extra home once with the name its row carries", () => {
    const seen = [
      one("copilot", "GitHub Copilot CLI"),
      one("claude-code", "Claude Code"),
      one("copilot@work", HOME),
      one("copilot@home", "GitHub Copilot CLI · ~/.copilot-home"),
    ];
    expect(copilotHomes(seen)).toEqual([
      ["copilot@work", HOME],
      ["copilot@home", "GitHub Copilot CLI · ~/.copilot-home"],
    ]);
  });

  it("never names an extra home after Copilot's other client", () => {
    const seen = [{ id: "copilot@work", name: HOME, also: "VS Code" }];
    expect(copilotHomes(seen)).toEqual([["copilot@work", HOME]]);
  });

  it("reads a distro's home as the same one, and keeps the first it sees", () => {
    const seen = [
      one("copilot@work", HOME),
      one("wsl:Ubuntu:copilot@work", "GitHub Copilot CLI · ~/.copilot-work (Ubuntu)"),
      one("wsl:Debian:copilot@lab", "GitHub Copilot CLI · ~/.copilot-lab"),
    ];
    expect(copilotHomes(seen)).toEqual([
      ["copilot@work", HOME],
      ["copilot@lab", "GitHub Copilot CLI · ~/.copilot-lab"],
    ]);
  });

  it("falls back to the id when a row has no name, and is empty with no extra home", () => {
    expect(copilotHomes([one("copilot@work", "")])).toEqual([["copilot@work", BY_ID]]);
    expect(copilotHomes([])).toEqual([]);
    expect(copilotHomes([one("copilot"), one("wsl:Ubuntu:copilot")])).toEqual([]);
    expect(copilotHomes([one("copilot@Work"), one("codex@work")])).toEqual([]);
  });
});

describe("hookAgentNamed", () => {
  it("names a listed agent as the list does", () => {
    for (const [id, name] of HOOK_AGENTS) expect(hookAgentNamed(id)).toBe(name);
  });

  it("names Copilot's other home by the name a row gave it, or by its id", () => {
    expect(hookAgentNamed("copilot@work")).toBe(BY_ID);
    expect(hookAgentNamed("copilot@work", [["copilot@work", "Work Copilot"]])).toBe("Work Copilot");
    expect(hookAgentNamed("copilot@work", [["copilot@lab", "Lab"]])).toBe(BY_ID);
  });

  it("keeps the id of an agent it does not know", () => {
    expect(hookAgentNamed("windsurf")).toBe("windsurf");
    expect(hookAgentNamed("copilot@")).toBe("copilot@");
  });
});

describe("a trigger naming Copilot's other home", () => {
  it("fits with one known agent, a home alone included, and not with none", () => {
    expect(triggerFits(trigger(["copilot@work"]))).toBe(true);
    expect(triggerFits(trigger(["nobody", "copilot@work"]))).toBe(true);
    expect(triggerFits(trigger(["nobody", "copilot@"]))).toBe(false);
    expect(triggerFits(trigger(["copilot@work"], 0))).toBe(false);
    expect(triggerFits(trigger(["copilot@work"], 1.5))).toBe(false);
  });

  it("is read and written in the hook's lines", () => {
    const text = "---\nagent: global/hook/g.sh\ntitle: g.sh\n---\nx\n";
    const next = withTrigger(text, trigger(["codex", "copilot@work"]));
    expect(next).toContain("hook-agents: [codex, copilot@work]");
    expect(triggerIn(next)?.agents).toEqual(["codex", "copilot@work"]);
  });

  it("is told in one line with the home's id", () => {
    expect(triggerSaid(trigger(["copilot@work", "codex"]))).toContain(`${BY_ID}, Codex`);
  });
});
