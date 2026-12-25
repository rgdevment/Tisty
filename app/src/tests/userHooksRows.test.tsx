import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import type { Wired } from "../core";
import { adopt } from "../locales";
import { askHookRegister, HookRegisterAsked } from "../ui/HookRegister";
import { TistyOwnRow } from "../ui/TistyOwn";
import type { AgentHook, HookLook } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const agent = (id: string, name: string, more: Partial<Wired> = {}): Wired => ({
  id,
  name,
  at: `/home/${id}`,
  wired: true,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: `${id}.json`, snippet: "{}" },
  hooks: { on: true, at: `/home/${id}/hooks.json` },
  ...more,
});

const inHere = (agentId: string, name: string, more: Partial<AgentHook> = {}): AgentHook => ({
  agent: agentId,
  name,
  at: `/home/${agentId}/hooks.json`,
  takes: true,
  installed: true,
  present: false,
  here: false,
  apart: false,
  unread: false,
  trustedByHand: false,
  stuck: null,
  ...more,
});

const look = (more: Partial<HookLook> = {}): HookLook => ({
  file: "guard",
  name: "guard.sh",
  script: "echo guarded\nexit 2\n",
  event: "before-tool",
  tools: "shell",
  timeout: 10,
  agents: ["claude-code", "codex"],
  print: "print-1",
  state: "waiting",
  door: true,
  kept: false,
  here: [inHere("claude-code", "Claude Code"), inHere("codex", "Codex")],
  distros: [],
  missing: null,
  came: null,
  ...more,
});

const synced = vi.fn();
const failed = vi.fn();

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
  ipc.answer = () => Promise.resolve(null);
  synced.mockClear();
  failed.mockClear();
  window.addEventListener(AGENTS_CHANGED, synced);
});

afterEach(() => {
  window.removeEventListener(AGENTS_CHANGED, synced);
});

const ask = async () => {
  render(<HookRegisterAsked file="guard" onFailed={failed} />);
  act(() => askHookRegister("guard"));
  return screen.findByRole("dialog");
};

const yes = () => screen.getByRole("button", { name: "Yes, register" }) as HTMLButtonElement;

describe("the register question of a hook", () => {
  it("shows the whole script and the files before the yes and registers the print it looked at", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    await ask();
    expect(screen.getByText("Register guard.sh on this computer")).toBeTruthy();
    expect(screen.getByText(/echo guarded/)).toBeTruthy();
    expect(screen.getByText("It writes in:")).toBeTruthy();
    expect(screen.getByText("Claude Code · /home/claude-code/hooks.json")).toBeTruthy();
    expect(screen.getByText("Codex · /home/codex/hooks.json")).toBeTruthy();
    expect(sent("agent_hook_register")).toHaveLength(0);
    fireEvent.click(yes());
    await waitFor(() => expect(sent("agent_hook_register")).toHaveLength(1));
    expect(sent("agent_hook_register")[0].args).toEqual({
      file: "guard",
      print: "print-1",
      distro: null,
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("lists in the register ask only the agents that take the hook and are installed", async () => {
    ipc.answer = () =>
      Promise.resolve(
        look({
          here: [
            inHere("claude-code", "Claude Code"),
            inHere("codex", "Codex", { takes: false }),
            inHere("cursor", "Cursor", { installed: false }),
          ],
        }),
      );
    await ask();
    expect(screen.getByText("Claude Code · /home/claude-code/hooks.json")).toBeTruthy();
    expect(screen.queryByText(/Codex ·/)).toBeNull();
    expect(screen.queryByText(/Cursor ·/)).toBeNull();
  });

  it("says no agent here can take the hook and keeps Yes, register off when none is installed", async () => {
    ipc.answer = () =>
      Promise.resolve(
        look({
          here: [
            inHere("claude-code", "Claude Code", { installed: false }),
            inHere("codex", "Codex", { takes: false }),
          ],
        }),
      );
    await ask();
    expect(screen.getByRole("alert").textContent).toMatch(/No agent on this computer can take/);
    expect(screen.queryByText("It writes in:")).toBeNull();
    expect(yes().disabled).toBe(true);
    fireEvent.click(yes());
    expect(sent("agent_hook_register")).toHaveLength(0);
  });

  it("enables Yes, register as soon as one agent can take the hook", async () => {
    ipc.answer = () =>
      Promise.resolve(
        look({
          here: [
            inHere("claude-code", "Claude Code", { installed: false }),
            inHere("codex", "Codex"),
          ],
        }),
      );
    await ask();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(yes().disabled).toBe(false);
  });

  it("tells the agents page once that a hook was registered", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    await ask();
    expect(synced).not.toHaveBeenCalled();
    fireEvent.click(yes());
    await waitFor(() => expect(synced).toHaveBeenCalledOnce());
    expect(failed).not.toHaveBeenCalled();
  });

  it("says nothing to the agents page when registering fails", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_register" ? Promise.reject("the file moved") : Promise.resolve(look());
    await ask();
    fireEvent.click(yes());
    await waitFor(() => expect(failed).toHaveBeenCalledWith("the file moved"));
    expect(synced).not.toHaveBeenCalled();
  });

  it("tells a short hook on every tool and a missing interpreter before the yes", async () => {
    ipc.answer = () =>
      Promise.resolve(look({ event: "before-tool", tools: "any", timeout: 3, missing: "sh" }));
    await ask();
    expect(screen.getByText(/It runs around every tool call with under 5 s/)).toBeTruthy();
    expect(screen.getByText(/finds nothing here to run a \.sh script/)).toBeTruthy();
    expect(yes()).toBeTruthy();
  });

  it("tells nothing when the hook is long enough and runs", async () => {
    ipc.answer = () => Promise.resolve(look({ timeout: 20, missing: null }));
    await ask();
    expect(screen.queryByText(/It runs around every tool call/)).toBeNull();
    expect(screen.queryByText(/finds nothing here to run/)).toBeNull();
  });

  it("says where the text came from, above the script", async () => {
    ipc.answer = () =>
      Promise.resolve(look({ came: { via: "Claude Code", at: "2026-11-19T10:42:00Z" } }));
    const dialog = await ask();
    expect(within(dialog).getByText(/An agent's proposal \(Claude Code/)).toBeTruthy();
  });
});

describe("the register dialog when no agent takes the hook", () => {
  const asked = async (here: AgentHook[]) => {
    ipc.answer = () => Promise.resolve(look({ agents: [], here }));
    return within(await ask());
  };

  it("says what Tisty looked for on the PATH for an agent that is not installed", async () => {
    const dialog = await asked([
      inHere("claude-code", "Claude Code", { installed: false, sought: "claude" }),
    ]);

    await dialog.findByText("No agent on this computer can take this hook:");
    expect(
      dialog.getByText(
        /Claude Code · Not found here: Tisty looks for its claude command on the PATH/,
      ),
    ).toBeTruthy();
  });

  it("gives an agent without that moment its own reason", async () => {
    const dialog = await asked([inHere("codex", "Codex", { takes: false })]);

    expect(await dialog.findByText("Codex · Has no such moment")).toBeTruthy();
  });
});

describe("the row of Tisty's own skills and hooks", () => {
  it("is one row whatever the agents are, with no Codex approval line", () => {
    render(
      <ul>
        <TistyOwnRow
          agents={[agent("claude", "Claude"), agent("codex", "Codex")]}
          depth={0}
          step={12}
          onHooks={vi.fn()}
        />
      </ul>,
    );
    expect(screen.getAllByRole("button")).toHaveLength(1);
    expect(screen.queryByText("Approve it in Codex with /hooks")).toBeNull();
  });
});
