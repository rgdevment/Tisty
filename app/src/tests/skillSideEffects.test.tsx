import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME } from "../agentsSync";
import type { Folded, Papers } from "../core";
import { type Desk, DeskProvider } from "../desk";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import { shortLeft } from "../skillMaking";
import SideLibrary from "../ui/SideLibrary";
import SkillsShort from "../ui/SkillsShort";
import SkillWhomChange from "../ui/SkillWhomChange";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  order: [] as string[],
  short: [] as unknown[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "agents_skills_short") return Promise.resolve(ipc.short);
    if (cmd === "agents_skill_plan") return Promise.resolve([]);
    if (cmd === "agents_skill_new") return Promise.resolve({ id: "new-doc", title: "x" });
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
    if (cmd === "icons" || cmd === "agents_rows") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

const desk = { papersChanged: vi.fn(() => ipc.order.push("papersChanged")) };
const withDesk = (node: React.ReactNode) => (
  <DeskProvider value={desk as unknown as Desk}>{node}</DeskProvider>
);

const SHORT = [
  { name: "a", file: "a.md", readers: ["Codex"] },
  { name: "b", file: "b.md", readers: [] },
];

beforeEach(() => {
  adopt("en");
  showAll();
  ipc.calls = [];
  ipc.order = [];
  ipc.short = [];
  desk.papersChanged.mockClear();
  shortLeft.put([]);
});

describe("the review of the skills Claude Code does not get", () => {
  const drawn = (node: React.ReactNode) => render(<ul>{node}</ul>);

  it("mounts its modal in the body, outside the row of the sidebar, and shows the names", async () => {
    ipc.short = SHORT;
    const { container } = drawn(<SkillsShort depth={0} step={12} />);
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    const dialog = screen.getByRole("dialog");
    expect(container.contains(dialog)).toBe(false);
    expect(document.body.contains(dialog)).toBe(true);
    expect(dialog.textContent).toContain("a");
    expect(dialog.textContent).toContain("b");
    expect(screen.getByText("Skills Claude Code does not get")).toBeTruthy();
  });

  it("reloads the papers when they are given to all", async () => {
    ipc.short = SHORT;
    drawn(withDesk(<SkillsShort depth={0} step={12} />));
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    fireEvent.click(screen.getByRole("button", { name: "Give them to all" }));
    await waitFor(() => expect(desk.papersChanged).toHaveBeenCalledOnce());
    expect(ipc.calls).toContain("agents_skills_to_all");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("gives them to all and closes without a desk", async () => {
    ipc.short = SHORT;
    drawn(<SkillsShort depth={0} step={12} />);
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    fireEvent.click(screen.getByRole("button", { name: "Give them to all" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(ipc.calls).toContain("agents_skills_to_all");
    expect(desk.papersChanged).not.toHaveBeenCalled();
  });
});

describe("saving for whom a skill is", () => {
  it("reloads the papers after saving and then closes", async () => {
    const onClose = vi.fn(() => ipc.order.push("close"));
    render(withDesk(<SkillWhomChange file="f.md" name="x" level="codex" onClose={onClose} />));
    fireEvent.click(screen.getByRole("radio", { name: /All your agents/ }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(desk.papersChanged).toHaveBeenCalledOnce();
    expect(ipc.order).toEqual(["papersChanged", "close"]);
  });

  it("saves and closes without a desk", async () => {
    const onClose = vi.fn();
    render(<SkillWhomChange file="f.md" name="x" level="codex" onClose={onClose} />);
    fireEvent.click(screen.getByRole("radio", { name: /All your agents/ }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
  });
});

describe("making a skill from the library", () => {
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

  const open = async (given: ReturnType<typeof hands>, withDeskOn: boolean) => {
    const library = (
      <SideLibrary papers={PAPERS} chosen={{ named: "docs" }} leaning="docs" {...given} />
    );
    render(withDeskOn ? withDesk(library) : library);
    for (let round = 0; round < 6; round += 1) {
      const shut = screen.queryAllByRole("button", { name: /^Open / });
      if (shut.length === 0) break;
      for (const one of shut) fireEvent.click(one);
    }
    return screen.findAllByRole("button", { name: "New skill" });
  };

  const make = async (pluses: HTMLElement[]) => {
    fireEvent.click(pluses[0]);
    const user = userEvent.setup();
    await user.type(screen.getByLabelText("Name"), "x");
    await user.type(screen.getByLabelText("What it is for"), "Does x");
    fireEvent.click(screen.getByRole("button", { name: "Create skill" }));
  };

  it("reloads the papers and then opens the new document", async () => {
    const given = hands();
    await make(await open(given, true));
    await waitFor(() => expect(given.onChoose).toHaveBeenCalledOnce());
    expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "new-doc" });
    expect(ipc.order).toEqual(["papersChanged", "choose"]);
  });

  it("still opens the new document without a desk", async () => {
    const given = hands();
    await make(await open(given, false));
    await waitFor(() =>
      expect(given.onChoose).toHaveBeenCalledWith({ named: "docs", doc: "new-doc" }),
    );
    expect(desk.papersChanged).not.toHaveBeenCalled();
  });
});
