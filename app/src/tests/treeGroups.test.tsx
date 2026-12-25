import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME } from "../agentsSync";
import type { Filed, Folded, Papers } from "../core";
import { showAll } from "../hiding";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { tellWent } from "../plugins/went";
import Tree from "../ui/Tree";

const ipc = vi.hoisted(() => ({ rows: [] as unknown[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      const shut = { makes: [], pages: false, moves: false, copies: false };
      return Promise.resolve({ plain: open, agents: open, ideas: shut, diary: shut });
    }
    if (cmd === "agents_rows") return Promise.resolve(ipc.rows);
    if (cmd === "plugin_kept") return Promise.resolve(null);
    if (cmd === "agents_state") {
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    }
    return Promise.resolve([]);
  },
}));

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

const doc = (id: string, title: string, at: string): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: false,
  away: false,
});

const FOLDERS = [
  folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON }),
  folder("G", "Global", "A"),
  folder("C", "Claude", "A", { holds: 1 }),
  folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } }),
  folder("MC", "Claude", "M", { agents: { mine: true, room: true } }),
];
const RULE = doc("r1", "Horario", "C");
const OWN = doc("m1", "Tono", "MC");
const GLOBAL = doc("g1", "Guard", "G");
const PAPERS: Papers = { folders: FOLDERS, docs: [RULE, OWN, GLOBAL] };

const ruleRow = {
  file: RULE.file,
  everyone: true,
  kind: "rule",
  level: "claude",
  name: "rules/horario.md",
  label: "Horario",
  skill: null,
};

beforeEach(() => {
  adopt("en");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = [ruleRow];
  setOpen([]);
});

afterEach(() => {
  tellWent([]);
  setOpen(null);
});

const unfold = async () => {
  for (let round = 0; round < 8; round += 1) {
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    const shut = screen.queryAllByRole("button", { name: /^(Open|Unfold|Expand) / });
    if (shut.length === 0) break;
    for (const one of shut) fireEvent.click(one);
  }
};

const drawn = () => render(<Tree papers={PAPERS} onOpen={vi.fn()} onFile={vi.fn()} />);

const notOpen = () => screen.queryByText(fill("pluginNotOpen", t("welcomePluginAgents")));

const inOwnFolders = () => {
  for (const [folder, id] of [
    ["C", "r1"],
    ["MC", "m1"],
    ["G", "g1"],
  ]) {
    const inside = document.getElementById(`holds-${folder}`) as HTMLElement;
    expect(inside.querySelectorAll(`[data-row="${id}"]`), id).toHaveLength(1);
    expect(document.querySelectorAll(`[data-row="${id}"]`), id).toHaveLength(1);
  }
};

describe("the folder of the agents while their plugin is shut", () => {
  it("says so once open, with why the documents are in folders and a way back", async () => {
    drawn();
    expect(notOpen()).toBeNull();
    await unfold();

    expect(await screen.findByText(fill("pluginNotOpen", t("welcomePluginAgents")))).toBeTruthy();
    expect(document.querySelector('[data-away="agents"]')?.textContent).toContain(
      t("agentsInFolders"),
    );
    expect(screen.getByRole("button", { name: t("tryAgain") })).toBeTruthy();
  });

  it("draws every document of the agents in its own folder", async () => {
    drawn();
    await unfold();
    inOwnFolders();
  });

  it("says nothing once the person turned it off, and keeps the documents", async () => {
    drawn();
    await unfold();
    await screen.findByRole("button", { name: t("tryAgain") });

    act(() => tellWent(["agents"]));
    await unfold();

    expect(notOpen()).toBeNull();
    expect(screen.queryByRole("button", { name: t("tryAgain") })).toBeNull();
    inOwnFolders();
  });
});
