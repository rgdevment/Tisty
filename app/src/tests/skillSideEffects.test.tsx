import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { type Desk, DeskProvider } from "../desk";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import { shortLeft } from "../skillMaking";
import SkillsShort from "../ui/SkillsShort";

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
