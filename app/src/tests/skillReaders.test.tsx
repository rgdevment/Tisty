import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import { keepTheirs, letReader, type SkillReader } from "../skillReaders";
import { AGENTS_CHANGED } from "../ui/AgentsKeeper";
import SkillReaders from "../ui/SkillReaders";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  readers: [] as unknown[],
  failing: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (ipc.failing) return Promise.reject(new Error("no"));
    if (cmd === "agents_skill_readers" || cmd === "agents_skill_reader_let")
      return Promise.resolve(ipc.readers);
    return Promise.resolve(null);
  },
}));

const reader = (said: SkillReader["said"], more: Partial<SkillReader> = {}): SkillReader => ({
  id: "kiro",
  named: "Kiro",
  folder: "/home/me/.kiro/skills",
  said,
  clashes: [],
  ...more,
});

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const drawn = () =>
  render(
    <ul>
      <SkillReaders depth={0} step={12} />
    </ul>,
  );

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.readers = [];
  ipc.failing = false;
});

afterEach(cleanup);

describe("asking an agent with a skills folder of its own", () => {
  it("asks once about an agent not yet asked, naming it and its folder", async () => {
    ipc.readers = [reader("unasked")];
    drawn();
    const note = await screen.findByRole("status");
    expect(note.textContent).toContain("Kiro reads skills too, in /home/me/.kiro/skills");
    expect(screen.getByRole("button", { name: "Yes, write them" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Not now" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Give your skills to Kiro" })).toBeNull();
  });

  it("says yes with the id of the agent and the answer it gets back replaces the asking", async () => {
    ipc.readers = [reader("unasked")];
    drawn();
    await screen.findByRole("status");
    ipc.readers = [reader("yes")];
    const changed = vi.fn();
    window.addEventListener(AGENTS_CHANGED, changed);
    await userEvent.click(screen.getByRole("button", { name: "Yes, write them" }));
    await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    expect(sent("agents_skill_reader_let")[0].args).toEqual({ id: "kiro", yes: true });
    expect(changed).toHaveBeenCalled();
    expect(screen.queryByRole("button")).toBeNull();
    window.removeEventListener(AGENTS_CHANGED, changed);
  });

  it("says not now and leaves a way back instead of asking again", async () => {
    ipc.readers = [reader("unasked")];
    drawn();
    await screen.findByRole("status");
    ipc.readers = [reader("notNow")];
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(sent("agents_skill_reader_let")[0].args).toEqual({ id: "kiro", yes: false });
    const later = await screen.findByRole("button", { name: "Give your skills to Kiro" });
    expect(screen.queryByRole("status")).toBeNull();
    ipc.readers = [reader("yes")];
    await userEvent.click(later);
    expect(sent("agents_skill_reader_let")[1].args).toEqual({ id: "kiro", yes: true });
    await waitFor(() => expect(screen.queryByRole("button")).toBeNull());
  });

  it("shows the way back for an agent told not now, and nothing for one that said yes", async () => {
    ipc.readers = [reader("notNow"), reader("yes", { id: "cline", named: "Cline" })];
    const { container } = drawn();
    await screen.findByRole("button", { name: "Give your skills to Kiro" });
    expect(screen.queryByRole("button", { name: "Give your skills to Cline" })).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
    expect(container.querySelectorAll("button")).toHaveLength(1);
  });

  it("draws nothing when no agent is left to ask or every one said yes", async () => {
    ipc.readers = [];
    const { container } = drawn();
    await waitFor(() => expect(sent("agents_skill_readers")).toHaveLength(1));
    expect(container.querySelector("li")).toBeNull();
    cleanup();
    ipc.readers = [reader("yes")];
    const again = drawn();
    await waitFor(() => expect(sent("agents_skill_readers")).toHaveLength(2));
    expect(again.container.querySelector("li")).toBeNull();
  });

  it("lists the skills of the agent's own that stay as they are", async () => {
    ipc.readers = [reader("unasked", { clashes: ["pdf", "lint"] })];
    drawn();
    const note = await screen.findByRole("status");
    expect(note.textContent).toContain("It already has skills of its own named pdf, lint");
  });

  it("asks about each agent apart", async () => {
    ipc.readers = [reader("unasked"), reader("unasked", { id: "cline", named: "Cline" })];
    drawn();
    await waitFor(() => expect(screen.getAllByRole("status")).toHaveLength(2));
    await userEvent.click(screen.getAllByRole("button", { name: "Yes, write them" })[1]);
    expect(sent("agents_skill_reader_let")[0].args).toEqual({ id: "cline", yes: true });
  });

  it("looks again when the agents change", async () => {
    ipc.readers = [];
    drawn();
    await waitFor(() => expect(sent("agents_skill_readers")).toHaveLength(1));
    ipc.readers = [reader("unasked")];
    act(() => {
      window.dispatchEvent(new Event(AGENTS_CHANGED));
    });
    await screen.findByRole("status");
  });

  it("stays quiet when looking fails", async () => {
    ipc.failing = true;
    const { container } = drawn();
    await waitFor(() => expect(sent("agents_skill_readers")).toHaveLength(1));
    expect(container.querySelector("li")).toBeNull();
  });

  it("speaks Spanish", async () => {
    adopt("es");
    ipc.readers = [reader("unasked")];
    drawn();
    await screen.findByRole("status");
    expect(screen.getByRole("button", { name: "Sí, escríbelas" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Ahora no" })).toBeTruthy();
  });
});

describe("the calls behind it", () => {
  it("lets a reader and tells the window, and keeps theirs the same way", async () => {
    const changed = vi.fn();
    window.addEventListener(AGENTS_CHANGED, changed);
    ipc.readers = [reader("yes")];
    expect(await letReader("kiro", true)).toEqual(ipc.readers);
    expect(changed).toHaveBeenCalledTimes(1);
    await keepTheirs("/home/me/.kiro/skills/x/SKILL.md", false);
    expect(sent("agents_skill_theirs")[0].args).toEqual({
      at: "/home/me/.kiro/skills/x/SKILL.md",
      keep: false,
    });
    expect(changed).toHaveBeenCalledTimes(2);
    window.removeEventListener(AGENTS_CHANGED, changed);
  });

  it("does not tell the window when the call fails", async () => {
    const changed = vi.fn();
    window.addEventListener(AGENTS_CHANGED, changed);
    ipc.failing = true;
    await expect(letReader("kiro", true)).rejects.toThrow();
    await expect(keepTheirs("/a", true)).rejects.toThrow();
    expect(changed).not.toHaveBeenCalled();
    window.removeEventListener(AGENTS_CHANGED, changed);
  });
});
