import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME, type AgentRow, folderShown } from "../agentsSync";
import type { Folded } from "../core";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import { AgentTrail } from "../ui/AgentCard";
import { whomOf } from "../ui/agentRows";

const ipc = vi.hoisted(() => ({
  rows: [] as unknown[],
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      const shut = { makes: [], pages: false, moves: false, copies: false };
      return Promise.resolve({ plain: open, agents: open, ideas: shut, diary: shut });
    }
    if (cmd === "agents_rows") return Promise.resolve(ipc.rows);
    if (cmd === "agents_state") {
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    }
    return Promise.resolve(cmd.startsWith("doc_") ? null : []);
  },
}));

vi.mock("../desk", () => {
  const desk = { papersChanged: vi.fn() };
  return { useDesk: () => desk, useDeskActs: () => desk };
});

const folder = (
  id: string,
  name: string,
  parent: string | null,
  more: Partial<Folded> = {},
): Folded => ({
  id,
  name,
  parent,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
  ...more,
});

const ROOT = folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON });
const GLOBAL = folder("G", "Global", "A", { holds: 3 });
const CLAUDE = folder("C", "Claude", "A", { holds: 1 });
const DESK = folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } });
const DESK_CLAUDE = folder("MC", "Claude", "M", { agents: { mine: true, room: true } });
const FOLDERS = [ROOT, GLOBAL, CLAUDE, DESK, DESK_CLAUDE];

const skillRow = (id: string, name: string, level: string, more: Partial<AgentRow> = {}) =>
  ({
    file: `f-${id}`,
    everyone: true,
    kind: "skill",
    level,
    name,
    label: name.split("/")[0],
    skill: name.split("/")[0],
    ...more,
  }) satisfies AgentRow;

beforeEach(() => {
  adopt("en");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = [];
  ipc.calls = [];
});

describe("how the folder of all computers reads", () => {
  const global = folder("G", "Global", "A");

  it("says all your computers for Global under Agents, in both languages", () => {
    expect(folderShown(global, FOLDERS)).toBe("All your computers");
    adopt("es");
    expect(folderShown(global, FOLDERS)).toBe("Todos tus equipos");
  });

  it("keeps Global without the folders, and any other folder by its own name", () => {
    expect(folderShown(global)).toBe("Global");
    expect(folderShown(CLAUDE, FOLDERS)).toBe("Claude");
    expect(folderShown(folder("x", "Global", null), FOLDERS)).toBe("Global");
    expect(folderShown(folder("y", "Global", "other"), FOLDERS)).toBe("Global");
  });

  it("draws the trail of a card with all your computers where Global stood", () => {
    render(<AgentTrail trail={[ROOT, GLOBAL]} />);
    expect(screen.getByRole("navigation").textContent).toBe("Agents/All your computers");
  });
});

describe("whom a skill of all the computers is for", () => {
  const row = (level: string, everyone = true, kind: AgentRow["kind"] = "skill") =>
    ({ ...skillRow("1", "x/SKILL.md", level), everyone, kind }) satisfies AgentRow;

  it("says all for a global one, shared for codex or the harness, and only the agent for the rest", () => {
    expect(whomOf(row("global"))).toBe("all");
    expect(whomOf(row("codex"))).toBe("shared");
    expect(whomOf(row("dsh"))).toBe("shared");
    expect(whomOf(row("claude"))).toBe("only Claude");
  });

  it("says it as well of a skill of one computer, and nothing of a rule or a row not yet known", () => {
    expect(whomOf(row("global", false))).toBe("all");
    expect(whomOf(row("codex", false))).toBe("shared");
    expect(whomOf(row("claude", false))).toBe("only Claude");
    expect(whomOf(row("claude", true, "rule"))).toBeUndefined();
    expect(whomOf(undefined)).toBeUndefined();
  });

  it("says it in Spanish", () => {
    adopt("es");
    expect(whomOf(row("global"))).toBe("todos");
    expect(whomOf(row("codex"))).toBe("compartida");
    expect(whomOf(row("claude"))).toBe("solo Claude");
  });
});
