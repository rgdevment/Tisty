import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME } from "../agentsSync";
import type { Folded, Papers } from "../core";
import { type Desk, DeskProvider } from "../desk";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import SideLibrary from "../ui/SideLibrary";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  order: [] as string[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "agent_hook_new") return Promise.resolve({ id: "hook-doc", title: "guard.sh" });
    if (cmd === "agent_rule_new") return Promise.resolve({ id: "rule-doc", title: "rule" });
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      const shut = { makes: [], pages: false, moves: false, copies: false };
      return Promise.resolve({ plain: open, agents: open, ideas: shut, diary: shut });
    }
    if (cmd === "agents_state") {
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    }
    if (cmd === "agents_skills_short") return Promise.resolve([]);
    if (cmd === "icons" || cmd === "agents_rows") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

const desk = { papersChanged: vi.fn(() => ipc.order.push("papersChanged")) };
const withDesk = (node: React.ReactNode) => (
  <DeskProvider value={desk as unknown as Desk}>{node}</DeskProvider>
);

const folder = (id: string, name: string, parent: string | null, more: Partial<Folded> = {}) =>
  ({
    id,
    name,
    parent,
    icon: null,
    color: null,
    holds: 0,
    archived: false,
    away: false,
    ...more,
  }) satisfies Folded;

const PAPERS: Papers = {
  folders: [
    folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON }),
    folder("G", "Global", "A", { holds: 1 }),
  ],
  docs: [
    {
      id: "d1",
      file: "f-d1",
      title: "Tono",
      folder: "G",
      archived: false,
      away: false,
      wrote: "2026-11-19T10:00:00Z",
    },
  ],
};

const hands = () => ({
  onLean: vi.fn(),
  onChoose: vi.fn(() => ipc.order.push("choose")),
  onHere: vi.fn(),
  onMove: vi.fn(),
  onFile: vi.fn(),
  onFolderMenu: vi.fn(),
  onDocMenu: vi.fn(),
  onDocsMenu: vi.fn(),
  onHereMenu: vi.fn(),
});

const open = async (given: ReturnType<typeof hands>, label: string, withDeskOn: boolean) => {
  const library = (
    <SideLibrary papers={PAPERS} chosen={{ named: "docs" }} leaning="docs" {...given} />
  );
  render(withDeskOn ? withDesk(library) : library);
  for (let round = 0; round < 6; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^Open / });
    if (shut.length === 0) break;
    for (const one of shut) fireEvent.click(one);
  }
  return screen.findAllByRole("button", { name: label });
};

const makeHook = async (pluses: HTMLElement[]) => {
  fireEvent.click(pluses[0]);
  const user = userEvent.setup();
  await user.type(screen.getByLabelText("Name"), "guard");
  fireEvent.click(screen.getByRole("button", { name: "Create" }));
};

beforeEach(() => {
  adopt("en");
  showAll();
  ipc.calls = [];
  ipc.order = [];
  desk.papersChanged.mockClear();
});

describe("making a hook from the library", () => {
  it("reloads the papers and then opens the new document", async () => {
    const given = hands();
    await makeHook(await open(given, "New hook", true));
    await waitFor(() => expect(given.onChoose).toHaveBeenCalledOnce());
    expect(ipc.calls).toContain("agent_hook_new");
    expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "hook-doc" });
    expect(desk.papersChanged).toHaveBeenCalledOnce();
    expect(ipc.order).toEqual(["papersChanged", "choose"]);
  });

  it("still opens the new document without a desk", async () => {
    const given = hands();
    await makeHook(await open(given, "New hook", false));
    await waitFor(() =>
      expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "hook-doc" }),
    );
    expect(desk.papersChanged).not.toHaveBeenCalled();
  });
});

describe("making a rule from the library", () => {
  const rulePlus = "New rule for all your agents, on all your computers";

  it("reloads the papers and then opens the new document", async () => {
    const given = hands();
    const pluses = await open(given, rulePlus, true);
    fireEvent.click(pluses[0]);
    await waitFor(() => expect(given.onChoose).toHaveBeenCalledOnce());
    expect(ipc.calls).toContain("agent_rule_new");
    expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "rule-doc" });
    expect(ipc.order).toEqual(["papersChanged", "choose"]);
  });

  it("still opens the new document without a desk", async () => {
    const given = hands();
    const pluses = await open(given, rulePlus, false);
    fireEvent.click(pluses[0]);
    await waitFor(() =>
      expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "rule-doc" }),
    );
    expect(desk.papersChanged).not.toHaveBeenCalled();
  });
});
