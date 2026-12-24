import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { movingAllowed } from "../agentsMoving";
import type { Filed, Folded, Papers } from "../core";
import { folderChoices, type Hands, hereChoices } from "../docMenus";
import { showAll } from "../hiding";
import { adopt, t } from "../locales";
import { tellWent } from "../plugins/went";
import { offered } from "../settingsRows";
import Agents from "../ui/Agents";
import Folder from "../ui/Folder";
import type { Choice } from "../ui/Menu";
import Tree from "../ui/Tree";
import { IDLE } from "../ui/working";
import { knownFor } from "./knownFor";

const ipc = vi.hoisted(() => ({ calls: [] as string[], state: null as unknown }));

vi.mock("../officialPlugins", () => ({ BRAINSTY_PLUGIN: true, AGENTS_PLUGIN: true }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "agents_state") return Promise.resolve(ipc.state);
    if (cmd === "agents_memory_waiting") return Promise.resolve(["G"]);
    if (cmd === "places_rules") return Promise.resolve(null);
    if (cmd === "agents_rows") return Promise.resolve([]);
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
    expect(ipc.calls).not.toContain("agents_drafts");

    await act(async () => tellWent([]));
    await settle();
    expect(screen.getByText(new RegExp(t("agentsNotSynced")))).toBeTruthy();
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
    expect([offered("agentsFolder"), offered("door")]).toEqual([false, true]);

    act(() => tellWent([]));
    expect(tab()).toBeTruthy();
    expect(offered("agentsFolder")).toBe(true);
  });
});
