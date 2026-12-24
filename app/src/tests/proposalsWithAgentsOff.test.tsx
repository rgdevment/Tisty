import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { t } from "../locales";
import { tellWent } from "../plugins/went";
import Docs from "../ui/Docs";

const RULE = "---\nagent: claude/rule/CLAUDE.md\n---\n# Reglas\n\nSé breve.\n";

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(true),
  save: () => Promise.resolve(null),
  open: () => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string) => {
    switch (cmd) {
      case "doc_read":
        return Promise.resolve(RULE);
      case "doc_backable":
        return Promise.resolve(false);
      case "capture_known":
        return Promise.resolve({ lists: [], tags: [] });
      case "read":
        return Promise.resolve({ title: "", tags: [], spans: [], offers: [] });
      case "agent_hook_look_wsl":
        return Promise.resolve([]);
      case "agent_doc":
        return Promise.resolve({
          kind: "rule",
          level: "claude",
          named: "Claude",
          name: "CLAUDE.md",
          label: "Reglas",
          code: false,
          folderOff: false,
          here: "applied",
          print: "p1",
          proposal: {
            print: "q1",
            via: "Claude Code",
            at: "2026-11-19T10:42:00Z",
            stale: false,
            unfit: null,
            against: null,
            signals: [],
            lines: [{ side: "file", text: "Tests always." }],
          },
          called: { title: "CLAUDE.md", of: { is: "mine" } },
          rivals: [],
          places: [],
          own: { about: null, fields: [], raw: null },
          missed: [],
          unasked: [],
          absent: [],
          copyTo: [],
          clipboard: false,
        });
      default:
        return Promise.resolve(null);
    }
  }),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({ above }: { above?: React.ReactNode }) => <div data-testid="sheet">{above}</div>,
}));

const known: Filed[] = [
  { id: "01A", file: "a3f1-0009", title: "", folder: "01C", archived: false, away: false },
];
const folder = (id: string, name: string, parent: string | null) => ({
  id,
  name,
  parent,
  icon: null,
  holds: 1,
  archived: false,
  away: false,
});
const folders = [folder("01R", "AGENTS", null), folder("01C", "Claude", "01R")];

beforeEach(() => tellWent(["agents"]));
afterEach(() => tellWent([]));

describe("an agent's document with a proposal while Agents is off", () => {
  it("shows the proposal without the card, and the card without the notice once it is on", async () => {
    render(
      <Docs
        open="a3f1-0009"
        known={known}
        folders={folders as never}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );
    const proposal = { name: t("agentProposalLabel") };
    expect(await screen.findByRole("region", proposal, { timeout: 3000 })).toBeTruthy();
    expect(screen.getByText(t("agentProposalsOff"))).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Reglas" })).toBeNull();
    expect(screen.queryByLabelText(t("agentFileTitle"))).toBeNull();

    act(() => tellWent([]));
    expect(await screen.findByRole("heading", { name: "Reglas" })).toBeTruthy();
    expect(screen.getByRole("region", proposal)).toBeTruthy();
    expect(screen.queryByText(t("agentProposalsOff"))).toBeNull();
  });
});
