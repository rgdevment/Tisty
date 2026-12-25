import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { movingAllowed } from "../agentsMoving";
import type { Filed, Folded, Papers } from "../core";
import { folderChoices, type Hands, hereChoices } from "../docMenus";
import { showAll } from "../hiding";
import { adopt, fill, t } from "../locales";
import { tellWent } from "../plugins/went";
import { found, offered } from "../settingsRows";
import Agents from "../ui/Agents";
import Folder from "../ui/Folder";
import type { Choice } from "../ui/Menu";
import Tree from "../ui/Tree";
import { IDLE } from "../ui/working";
import { knownFor } from "./knownFor";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  state: null as unknown,
  drafts: [] as unknown[],
  discarded: [] as unknown[],
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({ ask: () => Promise.resolve(true) }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: unknown) => {
    ipc.calls.push(cmd);
    if (cmd === "agents_state") return Promise.resolve(ipc.state);
    if (cmd === "agents_memory_waiting") return Promise.resolve(["G"]);
    if (cmd === "places_rules") return Promise.resolve(null);
    if (cmd === "agents_rows") return Promise.resolve([]);
    if (cmd === "agents_drafts") return Promise.resolve(ipc.drafts);
    if (cmd === "agent_draft_discard") {
      ipc.discarded.push(args);
      ipc.drafts = [];
    }
    return Promise.resolve(null);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

const settle = () => act(() => new Promise((ready) => setTimeout(ready, 0)));

const folded = (id: string, name: string, more: Partial<Folded> = {}): Folded => ({
  id,
  name,
  parent: null,
  icon: null,
  holds: 1,
  archived: false,
  away: false,
  ...more,
});

const root = folded("A", "AGENTS", { icon: "robot" });
const inside = folded("C", "Claude", { parent: "A" });
const waiting = folded("G", "Gemini", { parent: "A", agents: { mine: true, room: true } });
const plain = folded("W", "Casa");
const draft = {
  id: "d1",
  kind: "rule",
  name: "style",
  print: "p1",
  at: "2026-12-17T10:00:00Z",
  via: "claude-code",
  fits: true,
  files: [{ path: "style", text: "Spanish.\n" }],
  hook: null,
  whoms: [
    {
      here: true,
      assistant: "claude",
      suggested: true,
      files: [{ path: "rules/style.md", text: "Spanish.\n" }],
      lands: [],
      blocked: null,
    },
  ],
};
const filed = (id: string, at: string): Filed => ({
  id,
  file: `f-${id}`,
  title: `Doc ${id}`,
  folder: at,
  archived: false,
  away: false,
});

const hands = () =>
  ({
    papers: { folders: [plain, root, inside], docs: [] } as unknown as Papers,
    showing: null,
    newDoc: vi.fn(),
    newDiagram: vi.fn(),
    bringIn: vi.fn(),
    makeFolderIn: vi.fn(),
    rename: vi.fn(),
    parcels: { takeParcel: vi.fn(), packUp: vi.fn() },
    changed: vi.fn(),
    fail: vi.fn(),
    failWith: vi.fn(),
    noted: vi.fn(),
    open: vi.fn(),
    dropFolder: vi.fn(),
    dropDoc: vi.fn(),
    bringBack: vi.fn(),
    hangIt: vi.fn(),
  }) as unknown as Hands;

const keys = (choices: Choice[]) => choices.map((one) => one.key);
const SYNCS = ["agentsMore", "agentsSync", "agentsRescan", "agentsUnsync", "agentsTurn"];
const claude = { id: "claude", name: "Claude", on: true };
const syncing = { folder: "A", held: 0, consented: true, allOn: true, assistants: [claude] };

beforeEach(() => {
  adopt("en");
  showAll();
  tellWent(["agents"]);
  ipc.calls = [];
  ipc.state = syncing;
  ipc.drafts = [];
  ipc.discarded = [];
});

afterEach(() => tellWent([]));

describe("AGENTS while the person has its plugin off", () => {
  it("offers nothing that syncs in its menus, and all of it once it is back", () => {
    const h = hands();
    const menus = () =>
      [
        folderChoices(root, h, "syncs", syncing as never),
        folderChoices(root, h, "brought"),
        folderChoices(inside, h, "syncs", syncing as never),
        hereChoices(h, "A"),
      ].flatMap(keys);
    expect(menus().filter((key) => SYNCS.includes(key))).toEqual([]);
    expect(menus()).toContain("hide");
    expect(menus()).toContain("newDoc");

    tellWent([]);
    expect(new Set(menus().filter((key) => SYNCS.includes(key)))).toEqual(new Set(SYNCS));
  });

  it("moves a document with no question about the files of the agents", async () => {
    expect(await movingAllowed("doc", "D1", "A")).toBe(true);
    expect(ipc.calls).not.toContain("agents_moving");
  });

  it("keeps its page and its documents, with no word on syncing", async () => {
    ipc.state = { ...syncing, allOn: false };
    render(
      <Folder
        folder={root}
        folders={[root, inside, waiting]}
        docs={[filed("D1", "A")]}
        onOpen={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    await settle();
    expect(screen.getByText("Doc D1")).toBeTruthy();
    expect(screen.queryByText(new RegExp(t("agentsNotSynced")))).toBeNull();
    expect(ipc.calls).not.toContain("agents_memory_waiting");
    expect(screen.queryByRole("button", { name: new RegExp(`^${t("agentsRescan")}`) })).toBeNull();
    expect(ipc.calls).toContain("agents_drafts");
    expect(screen.queryByText(t("agentProposalsOff"))).toBeNull();

    await act(async () => tellWent([]));
    await settle();
    expect(screen.getByText(new RegExp(t("agentsNotSynced")))).toBeTruthy();
  });

  it("still lists the new proposals that wait, says Agents is off and discards them", async () => {
    ipc.drafts = [draft];
    render(
      <Folder folder={root} folders={[root, inside]} docs={[]} onOpen={vi.fn()} onHere={vi.fn()} />,
    );
    expect(await screen.findByText(fill("agentDraftsTitle", "1"))).toBeTruthy();
    expect(screen.getByText(t("agentProposalsOff"))).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: t("agentDiscardChange") }));
    await waitFor(() => expect(screen.queryByText(t("agentProposalsOff"))).toBeNull());
    expect(ipc.discarded).toEqual([{ id: "d1", print: "p1" }]);
    expect(screen.queryByText(fill("agentDraftsTitle", "1"))).toBeNull();
  });

  it("draws its folder in the tree like any other", async () => {
    render(
      <Tree
        papers={{ folders: [root, inside], docs: [filed("D1", "C")] } as unknown as Papers}
        unfolded
        onOpen={vi.fn()}
        onFile={vi.fn()}
      />,
    );
    await settle();
    expect(screen.getByRole("button", { name: "Doc D1" })).toBeTruthy();
    expect(screen.getByRole("button", { name: t("agentsName") })).toBeTruthy();
  });

  it("draws no grey row of its own while there is no folder yet", () => {
    const unborn = () =>
      screen.queryByRole("button", { name: `${t("agentsName")} — ${t("agentsUnbroughtSaid")}` });
    render(<Tree papers={{ folders: [], docs: [] }} onOpen={vi.fn()} onFile={vi.fn()} />);
    expect(screen.getByRole("button", { name: t("unfiled") })).toBeTruthy();
    expect(unborn()).toBeNull();

    act(() => tellWent([]));
    expect(unborn()).toBeTruthy();
  });

  it("leaves Connections with what connects an agent, and shows the folder's tab again when it is back", () => {
    const tab = () => screen.queryByRole("tab", { name: t("agentsTabFolder") });
    render(
      <Agents
        busy={IDLE}
        quietly={vi.fn()}
        tell={vi.fn()}
        fail={vi.fn()}
        known={knownFor()}
        sent="folder"
      />,
    );
    expect(tab()).toBeNull();
    expect(screen.getByRole("tab", { name: t("agentsTabWired") })).toBeTruthy();
    expect([offered("agentsFolder"), offered("measure"), offered("door")]).toEqual([
      false,
      false,
      true,
    ]);
    expect(found(t("skillUseSetting")).map((hit) => hit.id)).not.toContain("measure");
    expect(
      screen.getByRole("tab", { name: t("agentsTabDoor") }).getAttribute("aria-selected"),
    ).toBe("true");

    act(() => tellWent([]));
    expect(tab()).toBeTruthy();
    expect(offered("agentsFolder")).toBe(true);
  });
});
