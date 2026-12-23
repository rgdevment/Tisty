import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentGroups } from "../agentGroups";
import { AGENTS_CHANGED } from "../agentsSync";
import type { Filed, Wired } from "../core";
import { lookMeters } from "../hookMeter";
import { adopt } from "../locales";
import AgentGroupRows from "../ui/AgentGroupRows";
import { HookSeatFacts } from "../ui/HookSeats";
import { TistyOwnRow } from "../ui/TistyOwn";
import type { AgentHook, HookLook, Tried } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  meters: [] as unknown[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "agent_hook_meters") return Promise.resolve(ipc.meters);
    return ipc.answer(cmd, args ?? {});
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const inDialog = () => within(screen.getByRole("dialog"));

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

const doc = (file: string): Filed => ({
  id: `id-${file}`,
  file,
  title: file,
  folder: "global",
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
});

const GROUPS: AgentGroups = {
  rules: [],
  ruleTargets: [],
  skills: [],
  hooks: [],
  left: [],
  emptied: new Set(),
};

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

const RAN = [
  inHere("claude-code", "Claude Code", { present: true, here: true }),
  inHere("codex", "Codex", { present: true, here: true }),
];

const running = (more: Partial<HookLook> = {}): HookLook =>
  look({ state: "registered", kept: true, here: RAN, ...more });

const rows = (groups: Partial<AgentGroups>, onNewHook?: () => void) =>
  render(
    <ul>
      <AgentGroupRows
        groups={{ ...GROUPS, ...groups }}
        scope="here"
        sections={{ shut: () => false, turn: () => {} }}
        depth={0}
        step={12}
        paper={(one, _depth, trail) => (
          <li key={one.id}>
            {one.title}
            {trail}
          </li>
        )}
        skill={() => null}
        rowOf={() => ({})}
        tistySkills={false}
        agents={[]}
        onNewHook={onNewHook}
      />
    </ul>,
  );

const seats = (writable = true, fallback = "Not registered here") =>
  render(
    <dl>
      <HookSeatFacts file="guard" writable={writable} fallback={fallback} />
    </dl>,
  );

const synced = vi.fn();

beforeEach(async () => {
  adopt("en");
  ipc.meters = [];
  // The meters are one read kept by the module, so the last test's would answer for this one.
  await lookMeters();
  ipc.calls.length = 0;
  ipc.answer = () => Promise.resolve(null);
  synced.mockClear();
  window.addEventListener(AGENTS_CHANGED, synced);
});

afterEach(() => {
  window.removeEventListener(AGENTS_CHANGED, synced);
});

describe("Global's Hooks group", () => {
  it("draws the heading with its plus and the person's hooks with a dot and no buttons", async () => {
    ipc.answer = () => Promise.resolve(look());
    const onNewHook = vi.fn();
    rows({ hooks: [doc("guard")] }, onNewHook);
    expect(screen.getByText("Hooks")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "New hook" }));
    expect(onNewHook).toHaveBeenCalledOnce();
    expect(screen.getByText("guard")).toBeTruthy();
    await screen.findByRole("img", { name: "Waits to be registered" });
    expect(sent("agent_hook_look")[0].args).toEqual({ file: "guard" });
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Verify" })).toBeNull();
  });

  it("draws no Hooks heading when there is no plus, no hook and no Tisty hooks", () => {
    rows({});
    expect(screen.queryByText("Hooks")).toBeNull();
  });
});

describe("a hook's dot in the sidebar", () => {
  const FAILED = "Something failed: open it to see";
  const dotFor = async (more: Partial<HookLook>, said: string) => {
    ipc.answer = () => Promise.resolve(look(more));
    rows({ hooks: [doc("guard")] });
    const dot = await screen.findByRole("img", { name: said });
    expect(dot.getAttribute("title")).toBe(said);
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Verify" })).toBeNull();
    expect(screen.queryByText(/Registered|Not registered/)).toBeNull();
    expect(screen.queryByText(/WSL/)).toBeNull();
  };

  it("is green once it runs on this computer and in every distro", async () => {
    await dotFor(
      { ...running(), distros: [inDistro("Ubuntu", "registered")] },
      "Registered wherever it runs",
    );
  });

  it("is amber while this computer waits for its yes", async () => {
    await dotFor({ state: "waiting" }, "Waits to be registered");
  });

  it("is amber while a distro waits, even when this computer runs it", async () => {
    await dotFor(
      { ...running(), distros: [inDistro("Ubuntu", "waiting")] },
      "Waits to be registered",
    );
  });

  it("is amber when its words changed but the registered copy still runs", async () => {
    await dotFor({ state: "changed", kept: true }, "Waits to be registered");
  });

  it("is red when its words changed and the registered copy is gone", async () => {
    await dotFor({ state: "changed", kept: false }, FAILED);
  });

  it("is amber when a distro's words changed while its copy keeps running", async () => {
    await dotFor(running({ distros: [inDistro("Ubuntu", "changed")] }), "Waits to be registered");
  });

  it("is red when a distro's words changed and its registered copy is gone", async () => {
    await dotFor(running({ distros: [inDistro("Ubuntu", "changed", false)] }), FAILED);
  });

  it("is red when an installed agent that takes it lost its line", async () => {
    await dotFor(
      {
        ...running(),
        here: [
          inHere("claude-code", "Claude Code", { present: true, here: true }),
          inHere("codex", "Codex"),
        ],
      },
      FAILED,
    );
  });

  it("is red when an agent's line runs another Tisty", async () => {
    await dotFor(
      { ...running(), here: [...RAN, inHere("cursor", "Cursor", { present: true, here: false })] },
      FAILED,
    );
  });

  it("stays green with no Register beside another Tisty's line written by hand", async () => {
    await dotFor(
      {
        ...running(),
        here: [...RAN, inHere("cursor", "Cursor", { present: true, here: false, apart: true })],
      },
      "Registered wherever it runs",
    );
    cleanup();
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy());
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
  });

  it("stays green beside an agent file it cannot read or one written by hand", async () => {
    await dotFor(
      {
        ...running(),
        here: [
          ...RAN,
          inHere("cursor", "Cursor", { unread: true }),
          inHere("antigravity", "Antigravity", { apart: true }),
        ],
      },
      "Registered wherever it runs",
    );
  });

  it("is red when its kept script is gone", async () => {
    await dotFor({ ...running(), kept: false }, FAILED);
  });

  it("stays green beside an agent that is not installed", async () => {
    await dotFor(
      {
        state: "registered",
        kept: true,
        here: [
          inHere("claude-code", "Claude Code", { present: true, here: true }),
          inHere("cursor", "Cursor", { installed: false }),
        ],
      },
      "Registered wherever it runs",
    );
  });

  it("is red when its look fails, and tells the failure only on its card", async () => {
    ipc.answer = () => Promise.reject("the file moved");
    rows({ hooks: [doc("guard")] });
    expect(await screen.findByRole("img", { name: FAILED })).toBeTruthy();
    expect(screen.queryByText(/the file moved/)).toBeNull();
  });

  it("is grey for a hook that does not run here", async () => {
    await dotFor({ state: "elsewhere" }, "Does not run here");
  });

  it("is grey while the agents' door is shut", async () => {
    await dotFor({ state: "registered", kept: true, door: false }, "Does not run here");
  });

  it("turns green when its card registers it", async () => {
    ipc.answer = (cmd) => Promise.resolve(cmd === "agent_hook_register" ? running() : look());
    rows({ hooks: [doc("guard")] });
    render(
      <dl>
        <HookSeatFacts file="guard" writable fallback="" />
      </dl>,
    );
    await screen.findByRole("img", { name: "Waits to be registered" });
    fireEvent.click(await screen.findByRole("button", { name: "Register" }));
    fireEvent.click(await screen.findByRole("button", { name: "Yes, register" }));
    expect(await screen.findByRole("img", { name: "Registered wherever it runs" })).toBeTruthy();
  });
});

describe("a hook's rows on its card", () => {
  it("says this computer's state with Register and Verify beside it", async () => {
    ipc.answer = () => Promise.resolve(look());
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Register" })).toBeTruthy());
    expect(screen.getByText("This computer")).toBeTruthy();
    expect(screen.getByText("Not registered here")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy();
  });

  it("says the state and offers nothing when the card cannot be written", async () => {
    ipc.answer = () => Promise.resolve(look({ distros: [inDistro("Ubuntu", "waiting")] }));
    seats(false);
    await waitFor(() => expect(screen.getByText("Not registered there")).toBeTruthy());
    expect(screen.getByText("Not registered here")).toBeTruthy();
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("says what the page knows while it has no look, and the failure under it", async () => {
    ipc.answer = () => Promise.reject("the file moved");
    seats();
    await waitFor(() => expect(screen.getByText(/the file moved/)).toBeTruthy());
    expect(screen.getByText("Not registered here")).toBeTruthy();
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("offers only Verify on a registered seat, and Register on one that changed", async () => {
    ipc.answer = () => Promise.resolve(running({ distros: [inDistro("Ubuntu", "changed")] }));
    seats();
    await waitFor(() => expect(screen.getByText("Ubuntu · WSL")).toBeTruthy());
    expect(screen.getAllByRole("button", { name: "Verify" })).toHaveLength(2);
    const register = screen.getByRole("button", { name: "Register" });
    expect(register.closest("div")?.textContent).toContain("Ubuntu · WSL");
  });

  it("offers taking it out of the agents on a registered seat and on a changed one, not on a waiting one", async () => {
    ipc.answer = () =>
      Promise.resolve(
        running({
          distros: [inDistro("Ubuntu", "changed"), inDistro("Debian", "waiting")],
        }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Debian · WSL")).toBeTruthy());
    const links = screen.getAllByRole("button", { name: "Take it out of the agents" });
    expect(links).toHaveLength(2);
    expect(links[1].closest("div")?.textContent).toContain("Ubuntu · WSL");
    expect(links[1].closest("div")?.textContent).not.toContain("Debian");
  });

  it("offers no taking out on a hook that waits to be registered", async () => {
    ipc.answer = () => Promise.resolve(look());
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Register" })).toBeTruthy());
    expect(screen.queryByRole("button", { name: "Take it out of the agents" })).toBeNull();
  });

  it("takes this computer's hook out from its own row once confirmed, with no distro", async () => {
    ipc.answer = (cmd) => Promise.resolve(cmd === "agent_hook_unregister" ? look() : running());
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    await screen.findByRole("dialog");
    expect(inDialog().getByText(/Claude Code · /)).toBeTruthy();
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(inDialog().getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    await screen.findByRole("dialog");
    fireEvent.click(inDialog().getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: null,
      back: true,
    });
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
  });

  const OUT = {
    agent: "claude-code",
    at: "/home/me/.claude/settings.json",
    raw: '{ "type": "command", "command": "bash ~/guard.sh" }',
    print: "p",
    script: "/home/me/guard.sh",
    state: "taken",
    codex: false,
  };

  const takingOut = async (originals: unknown) => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_originals"
          ? originals
          : cmd === "agent_hook_unregister"
            ? look()
            : running(),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    await screen.findByRole("dialog");
    fireEvent.click(inDialog().getByRole("button", { name: "Yes, take it out" }));
  };

  it("asks about an entry Tisty took out before its own copy leaves, and puts it back on a yes", async () => {
    await takingOut([OUT, { ...OUT, agent: "codex", state: "offer" }]);
    await waitFor(() => expect(inDialog().getByText(OUT.raw)).toBeTruthy());
    expect(inDialog().getByText(/out of \/home\/me\/\.claude\/settings\.json/)).toBeTruthy();
    expect(inDialog().getByText(/Claude Code will no longer run this script/)).toBeTruthy();
    expect(inDialog().queryByText(/Codex will no longer/)).toBeNull();
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(inDialog().getByRole("button", { name: "Yes, put it back" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: null,
      back: true,
    });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("takes the hook out without putting the entry back on a no", async () => {
    await takingOut([{ ...OUT, state: "putBack" }]);
    await waitFor(() => expect(inDialog().getByText(OUT.raw)).toBeTruthy());
    fireEvent.click(inDialog().getByRole("button", { name: "No, leave it without this script" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: null,
      back: false,
    });
  });

  it("changes nothing when that question is closed unanswered", async () => {
    await takingOut([OUT]);
    await waitFor(() => expect(inDialog().getByText(OUT.raw)).toBeTruthy());
    fireEvent.click(inDialog().getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    expect(screen.getByText("Registered")).toBeTruthy();
  });

  it("asks nothing when no entry is out, or when what is out cannot be read", async () => {
    await takingOut([{ ...OUT, state: "offer" }]);
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: null,
      back: true,
    });
    cleanup();
    ipc.calls.length = 0;
    await takingOut(null);
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toMatchObject({ back: true });
  });

  it("offers Register again on a registered seat whose script is gone", async () => {
    ipc.answer = () => Promise.resolve(running({ kept: false }));
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Register" })).toBeTruthy());
    expect(screen.getByText("Registered")).toBeTruthy();
  });

  it("offers Register again when an installed agent lost its line", async () => {
    ipc.answer = () =>
      Promise.resolve(
        running({
          here: [
            inHere("claude-code", "Claude Code", { present: true, here: true }),
            inHere("codex", "Codex"),
          ],
        }),
      );
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Register" })).toBeTruthy());
  });

  it("offers Register again when an agent's line runs another Tisty", async () => {
    ipc.answer = () =>
      Promise.resolve(
        running({ here: [...RAN, inHere("cursor", "Cursor", { present: true, here: false })] }),
      );
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Register" })).toBeTruthy());
  });

  it("offers no Register again for a file it cannot read, which Verify explains", async () => {
    ipc.answer = () =>
      Promise.resolve(running({ here: [...RAN, inHere("cursor", "Cursor", { unread: true })] }));
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy());
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
  });

  it("offers no Register again for an agent that is not installed", async () => {
    ipc.answer = () =>
      Promise.resolve(
        running({ here: [...RAN, inHere("cursor", "Cursor", { installed: false })] }),
      );
    seats();
    await waitFor(() => expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy());
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
  });

  it("offers no Register for a hook that is for another computer, and keeps the page's words", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "elsewhere" }));
    seats(true, "No: another computer's");
    await waitFor(() => expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy());
    expect(screen.getByText("No: another computer's")).toBeTruthy();
    expect(screen.queryByText("For another computer")).toBeNull();
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
    expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy();
  });

  it("shows the whole script and the files before the yes and registers the print it looked at", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() =>
      expect(screen.getByText("Register guard.sh on this computer")).toBeTruthy(),
    );
    expect(screen.getByText(/echo guarded/)).toBeTruthy();
    expect(screen.getByText("It writes in:")).toBeTruthy();
    expect(screen.getByText("Claude Code · /home/claude-code/hooks.json")).toBeTruthy();
    expect(screen.getByText("Codex · /home/codex/hooks.json")).toBeTruthy();
    expect(sent("agent_hook_register")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Yes, register" }));
    await waitFor(() => expect(sent("agent_hook_register")).toHaveLength(1));
    expect(sent("agent_hook_register")[0].args).toEqual({
      file: "guard",
      print: "print-1",
      distro: null,
    });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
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
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText("It writes in:")).toBeTruthy());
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
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() =>
      expect(screen.getByRole("alert").textContent).toMatch(/No agent on this computer can take/),
    );
    expect(screen.queryByText("It writes in:")).toBeNull();
    const yes = screen.getByRole("button", { name: "Yes, register" }) as HTMLButtonElement;
    expect(yes.disabled).toBe(true);
    fireEvent.click(yes);
    expect(sent("agent_hook_register")).toHaveLength(0);
    expect(screen.getByText("Not registered here")).toBeTruthy();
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
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText("It writes in:")).toBeTruthy());
    expect(screen.queryByRole("alert")).toBeNull();
    const yes = screen.getByRole("button", { name: "Yes, register" }) as HTMLButtonElement;
    expect(yes.disabled).toBe(false);
  });

  it("says in verify what each agent holds and the Codex approval only where it is present", async () => {
    ipc.answer = () =>
      Promise.resolve(
        look({
          state: "registered",
          kept: true,
          here: [
            inHere("claude-code", "Claude Code", { present: true, here: true }),
            inHere("codex", "Codex", { present: true, here: true, trustedByHand: true }),
            inHere("cursor", "Cursor", { installed: false }),
            inHere("copilot", "Copilot", { takes: false }),
            inHere("gemini-cli", "Gemini", { present: true, here: false }),
            inHere("antigravity", "Antigravity", { apart: true }),
          ],
        }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => expect(screen.getAllByText(/Registered, runs this Tisty/)).toHaveLength(2));
    expect(screen.getAllByText("Approve it in Codex with /hooks")).toHaveLength(1);
    expect(screen.getByText(/Not installed here/)).toBeTruthy();
    expect(screen.getByText(/Has no such moment/)).toBeTruthy();
    expect(screen.getByText(/Runs another Tisty/)).toBeTruthy();
  });

  it("tells a Factory refusal in verify with its own sentence in place of the plain one", async () => {
    ipc.answer = () =>
      Promise.resolve(
        look({
          state: "registered",
          here: [
            inHere("factory", "Factory Droid", {
              apart: true,
              shadow: { why: "settings", event: "PreToolUse" },
            }),
            inHere("antigravity", "Antigravity", { apart: true }),
          ],
        }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() =>
      expect(screen.getByText(/has hooks of your own at PreToolUse/)).toBeTruthy(),
    );
    expect(screen.getAllByText(/has hooks of your own/)).toHaveLength(1);
  });

  it("asks before trying it once and shows what it said and how it ended", async () => {
    const tried: Tried = {
      code: 2,
      said: "no rm here",
      timedOut: false,
      tookMs: 41,
      missing: null,
    };
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_try" ? tried : look({ state: "registered", kept: true }));
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Try it once" })).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    expect(sent("agent_hook_try")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    await waitFor(() =>
      expect(screen.getByText(/It ended with 2: it stops the call/)).toBeTruthy(),
    );
    expect(sent("agent_hook_try")[0].args).toEqual({
      file: "guard",
      print: "print-1",
      distro: null,
    });
    expect(screen.getByText(/41 ms/)).toBeTruthy();
    expect(screen.getByText("no rm here")).toBeTruthy();
  });

  it("shows the script again before trying a hook that is not registered yet", async () => {
    ipc.answer = () => Promise.resolve(look());
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Try it once" })).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    expect(screen.getByText(/echo guarded/)).toBeTruthy();
  });

  it("says a missing interpreter and a time out in words", async () => {
    let answer: Tried = { code: null, said: "", timedOut: false, tookMs: 0, missing: "ps1" };
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_try" ? answer : look({ state: "registered", kept: true }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    await waitFor(() => expect(screen.getByText(/ps1/)).toBeTruthy());
    answer = { code: null, said: "", timedOut: true, tookMs: 10000, missing: null };
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    await waitFor(() => expect(screen.getByText(/10000 ms/)).toBeTruthy());
  });

  const tryingFailsWith = async (code: string, name: string) => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_try"
        ? Promise.reject({ code, name })
        : Promise.resolve(look({ state: "registered", kept: true }));
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
  };

  it("says a script it could not keep hold of was ended, not that a file failed", async () => {
    await tryingFailsWith("agentHookUntied", "Acceso denegado. (os error 5)");
    await waitFor(() =>
      expect(
        screen.getByText(
          "Tisty could not keep hold of what this script starts, so it ended it right away. Try again in a moment.",
        ),
      ).toBeTruthy(),
    );
    expect(screen.queryByText(/could not be written/)).toBeNull();
    expect(screen.queryByText(/Acceso denegado|os error 5/)).toBeNull();
  });

  it("still names what could not be written when trying it fails to write", async () => {
    await tryingFailsWith("cannotWrite", "guard.sh");
    await waitFor(() => expect(screen.getByText("guard.sh could not be written")).toBeTruthy());
  });

  it("shows only how the last try ended, whether it failed or not", async () => {
    const again = () => {
      fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
      fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    };
    const failed = /could not keep hold/;
    const passed = /It ended with 0/;
    await tryingFailsWith("agentHookUntied", "denied");
    await waitFor(() => expect(screen.getByText(failed)).toBeTruthy());

    const failing = ipc.answer;
    const tried: Tried = { code: 0, said: "", timedOut: false, tookMs: 41, missing: null };
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_try" ? tried : look({ state: "registered", kept: true }));
    again();
    await waitFor(() => expect(screen.getByText(passed)).toBeTruthy());
    expect(screen.queryByText(failed)).toBeNull();

    ipc.answer = failing;
    again();
    await waitFor(() => expect(screen.getByText(failed)).toBeTruthy());
    expect(screen.queryByText(passed)).toBeNull();
  });

  it("takes a registered hook out of the agents from verify, once confirmed", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_unregister" ? look() : look({ state: "registered", kept: true }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(inDialog().getByRole("button", { name: "Take it out of the agents" }));
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: null,
      back: true,
    });
  });

  it("tells the agents page once that a hook was registered", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => screen.getByRole("button", { name: "Yes, register" }));
    expect(synced).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Yes, register" }));
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    expect(synced).toHaveBeenCalledOnce();
  });

  it("tells the agents page once that a hook was taken out", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_unregister" ? look() : look({ state: "registered", kept: true }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    expect(synced).toHaveBeenCalledOnce();
  });

  it("says nothing to the agents page when registering fails", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_register" ? Promise.reject("the file moved") : Promise.resolve(look());
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => screen.getByRole("button", { name: "Yes, register" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, register" }));
    await waitFor(() => expect(screen.getByText(/the file moved/)).toBeTruthy());
    expect(synced).not.toHaveBeenCalled();
    expect(screen.getByText("Not registered here")).toBeTruthy();
  });

  it("says nothing to the agents page when taking it out fails", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_unregister"
        ? Promise.reject("the file moved")
        : Promise.resolve(look({ state: "registered", kept: true }));
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(screen.getByText(/the file moved/)).toBeTruthy());
    expect(synced).not.toHaveBeenCalled();
  });

  it("warns in verify when the door is shut or the kept script is gone", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "registered", door: false, kept: false }));
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => expect(screen.getByText(/The agents' door is closed/)).toBeTruthy());
    expect(screen.getByText("Its script is no longer here: register it again")).toBeTruthy();
  });
});

const inDistro = (
  name: string,
  state: "registered" | "waiting" | "changed",
  kept = state !== "waiting",
) => ({ name, state, kept });

const openVerify = async (index: number) => {
  await waitFor(() =>
    expect(screen.getAllByRole("button", { name: "Verify" }).length).toBeGreaterThan(index),
  );
  fireEvent.click(screen.getAllByRole("button", { name: "Verify" })[index]);
};

describe("a hook in a WSL distro", () => {
  const withDistros = (more: Partial<HookLook> = {}) =>
    running({
      distros: [inDistro("Ubuntu", "waiting"), inDistro("Debian", "registered")],
      ...more,
    });

  it("draws one row per distro with its own state and its own links", async () => {
    ipc.answer = () => Promise.resolve(withDistros());
    seats();
    await waitFor(() => expect(screen.getByText("Ubuntu · WSL")).toBeTruthy());
    expect(screen.getByText("Debian · WSL")).toBeTruthy();
    expect(screen.getByText("Not registered there")).toBeTruthy();
    expect(screen.getAllByText("Registered")).toHaveLength(2);
    expect(screen.getAllByRole("button", { name: "Register" })).toHaveLength(1);
    expect(screen.getAllByRole("button", { name: "Verify" })).toHaveLength(3);
  });

  it("draws no distro row when the look has none", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "registered", kept: true }));
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    expect(screen.queryByText(/WSL/)).toBeNull();
  });

  it("asks in the distro's name and registers there with its name", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_look_wsl" ? [inHere("claude-code", "Claude Code")] : withDistros(),
      );
    seats();
    await waitFor(() => screen.getByText(/Ubuntu · WSL/));
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText("Register guard.sh in Ubuntu · WSL")).toBeTruthy());
    expect(sent("agent_hook_look_wsl")[0].args).toEqual({ file: "guard", distro: "Ubuntu" });
    expect(sent("agent_hook_register")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Yes, register" }));
    await waitFor(() => expect(sent("agent_hook_register")).toHaveLength(1));
    expect(sent("agent_hook_register")[0].args).toEqual({
      file: "guard",
      print: "print-1",
      distro: "Ubuntu",
    });
  });

  it("verifies, tries and takes a hook out in that distro only", async () => {
    const tried: Tried = { code: 0, said: "", timedOut: false, tookMs: 12, missing: null };
    ipc.answer = (cmd) => {
      if (cmd === "agent_hook_look_wsl") {
        return Promise.resolve([
          inHere("claude-code", "Claude Code", { present: true, here: true }),
        ]);
      }
      if (cmd === "agent_hook_try") return Promise.resolve(tried);
      return Promise.resolve(withDistros());
    };
    seats();
    await waitFor(() => screen.getByText(/Debian · WSL/));
    await openVerify(2);
    await waitFor(() => expect(screen.getByText(/Verify · guard.sh · Debian · WSL/)).toBeTruthy());
    expect(sent("agent_hook_look_wsl")[0].args).toEqual({ file: "guard", distro: "Debian" });
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    expect(screen.getByText(/inside Debian/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    await waitFor(() => expect(sent("agent_hook_try")).toHaveLength(1));
    expect(sent("agent_hook_try")[0].args).toEqual({
      file: "guard",
      print: "print-1",
      distro: "Debian",
    });
    fireEvent.click(inDialog().getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: "Debian",
      back: true,
    });
  });

  it("takes a hook out of one distro from its own row, naming that distro", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_look_wsl"
          ? [inHere("claude-code", "Claude Code", { present: true, here: true })]
          : withDistros(),
      );
    seats();
    await waitFor(() => screen.getByText(/Debian · WSL/));
    const links = screen.getAllByRole("button", { name: "Take it out of the agents" });
    expect(links).toHaveLength(2);
    expect(links[1].closest("div")?.textContent).toContain("Debian · WSL");
    fireEvent.click(links[1]);
    await screen.findByRole("dialog");
    expect(inDialog().getByText(/Debian · WSL/)).toBeTruthy();
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(inDialog().getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({
      file: "guard",
      distro: "Debian",
      back: true,
    });
  });

  it("says a missing interpreter by the distro and not by this computer", async () => {
    const tried: Tried = { code: null, said: "", timedOut: false, tookMs: 5, missing: "ps1" };
    ipc.answer = (cmd) => {
      if (cmd === "agent_hook_look_wsl") {
        return Promise.resolve([inHere("claude-code", "Claude Code")]);
      }
      if (cmd === "agent_hook_try") return Promise.resolve(tried);
      return Promise.resolve(withDistros());
    };
    seats();
    await waitFor(() => screen.getByText(/Debian · WSL/));
    await openVerify(2);
    await waitFor(() => screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
    await waitFor(() =>
      expect(screen.getByText(/Nothing in Debian runs a \.ps1 script/)).toBeTruthy(),
    );
    expect(screen.queryByText(/Nothing on this computer runs/)).toBeNull();
  });

  it("keeps the failure of a distro look on the row and opens nothing", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_look_wsl"
        ? Promise.reject("the distro is off")
        : Promise.resolve(withDistros());
    seats();
    await waitFor(() => screen.getByText(/Ubuntu · WSL/));
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText(/the distro is off/)).toBeTruthy());
    expect(screen.queryByText("Yes, register")).toBeNull();
  });
});

describe("what a hook tried once says by its moment", () => {
  const triedAt = async (event: HookLook["event"], tried: Tried) => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_try" ? tried : look({ event, state: "registered", kept: true }),
      );
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Try it once" }));
    fireEvent.click(screen.getByRole("button", { name: "Run it" }));
  };
  const ended = (code: number | null): Tried => ({
    code,
    said: "",
    timedOut: false,
    tookMs: 3,
    missing: null,
  });

  it("hands the turn back once for a 2 at turn end", async () => {
    await triedAt("stop", ended(2));
    await waitFor(() =>
      expect(screen.getByText(/It ended with 2: it hands the turn back once/)).toBeTruthy(),
    );
  });

  it("says the turn ends for any other code at turn end", async () => {
    await triedAt("stop", ended(0));
    await waitFor(() => expect(screen.getByText(/It ended with 0: the turn ends/)).toBeTruthy());
  });

  it("stops the call for a 2 before a tool", async () => {
    await triedAt("before-tool", ended(2));
    await waitFor(() =>
      expect(screen.getByText(/It ended with 2: it stops the call/)).toBeTruthy(),
    );
  });

  it("lets the call through for a 2 at any other moment", async () => {
    await triedAt("after-tool", ended(2));
    await waitFor(() =>
      expect(screen.getByText(/It ended with 2: it lets the call through/)).toBeTruthy(),
    );
  });
});

describe("the row of Tisty's own skills and hooks", () => {
  const tisty = (agents: Wired[]) =>
    render(
      <ul>
        <TistyOwnRow agents={agents} depth={0} step={12} onHooks={vi.fn()} />
      </ul>,
    );

  it("is one row whatever the agents are, with no Codex approval line", () => {
    tisty([agent("claude", "Claude"), agent("codex", "Codex")]);
    expect(screen.getAllByRole("button")).toHaveLength(1);
    expect(screen.queryByText("Approve it in Codex with /hooks")).toBeNull();
  });

  it("sits apart from the person's hooks, in the From Tisty group", () => {
    render(
      <ul>
        <AgentGroupRows
          groups={{ ...GROUPS, hooks: [doc("guard")] }}
          scope="here"
          sections={{ shut: () => false, turn: () => {} }}
          depth={0}
          step={12}
          paper={(one) => <li key={one.id}>{one.title}</li>}
          skill={() => null}
          rowOf={() => ({})}
          tistySkills={false}
          agents={[agent("claude", "Claude")]}
          onHooks={vi.fn()}
        />
      </ul>,
    );
    const person = screen.getByText("guard");
    const from = screen.getByText("From Tisty");
    const row = screen.getByRole("button", { name: /^Tisty's skills and hooks:/ });
    const follows = (a: Node, b: Node) =>
      Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
    expect(follows(person, from)).toBe(true);
    expect(follows(from, row)).toBe(true);
  });
});

describe("a hook's meter on its dot and in its Register ask", () => {
  const WARNS = "Slow or with unchecked calls: open it to see";
  const metered = (more: Record<string, unknown> = {}) => ({
    hook: "guard.sh",
    file: "guard",
    calls: 9,
    timed: 9,
    typicalMs: 100,
    slowMs: 200,
    slowShare: 0.1,
    timeoutS: 10,
    unchecked: 2,
    counts: {},
    tools: [],
    seats: [],
    ran: 9,
    totalMs: 900,
    acted: 0,
    first: "2026-11-20T10:00:00Z",
    days: [],
    slowest: [],
    toolsRest: null,
    versions: [],
    version: null,
    last: "2026-12-08T10:00:00Z",
    warning: { slow: false, unchecked: 2, most: "failed", last: "2026-12-08T10:00:00Z" },
    score: null,
    ...more,
  });

  it("turns amber and hollow when it would be green and its meter warns", async () => {
    ipc.meters = [metered()];
    ipc.answer = () => Promise.resolve(running());
    rows({ hooks: [doc("guard")] });
    const dot = await screen.findByRole("img", { name: WARNS });
    expect(dot.getAttribute("data-dot")).toBe("warns");
  });

  it("stays green when its meter has no warning or belongs to another hook", async () => {
    ipc.meters = [metered({ warning: null }), metered({ hook: "other.sh" })];
    ipc.answer = () => Promise.resolve(running());
    rows({ hooks: [doc("guard")] });
    await screen.findByRole("img", { name: "Registered wherever it runs" });
    await act(() => lookMeters());
    expect(screen.queryByRole("img", { name: WARNS })).toBeNull();
  });

  it("leaves the dot on when its grade is low and its meter does not warn", async () => {
    const score = {
      grade: 1,
      wait: null,
      before: null,
      cap: null,
      since: null,
      parts: [],
      signals: null,
    };
    ipc.meters = [metered({ warning: null, score })];
    ipc.answer = () => Promise.resolve(running());
    rows({ hooks: [doc("guard")] });
    const dot = await screen.findByRole("img", { name: "Registered wherever it runs" });
    await act(() => lookMeters());
    expect(dot.getAttribute("data-dot")).toBe("on");
    expect(screen.queryByRole("img", { name: WARNS })).toBeNull();
  });

  it("keeps the dot of a hook that waits or failed even when its meter warns", async () => {
    ipc.meters = [metered()];
    ipc.answer = () => Promise.resolve(look({ state: "waiting" }));
    rows({ hooks: [doc("guard")] });
    expect(await screen.findByRole("img", { name: "Waits to be registered" })).toBeTruthy();
    await act(() => lookMeters());
    expect(screen.queryByRole("img", { name: WARNS })).toBeNull();
  });

  describe("the note that its latest call ran an earlier version", () => {
    const OLDER = /Its latest call ran an earlier version/;
    const ranBefore = () => metered({ warning: null, version: "print-0" });

    it("shows when the hook changed and the meter's version is not a prefix of its print", async () => {
      ipc.meters = [ranBefore()];
      ipc.answer = () => Promise.resolve(look({ state: "changed", print: "print-1" }));
      seats();
      expect((await screen.findByText(OLDER)).getAttribute("role")).toBe("note");
    });

    it("stays quiet when the hook is registered or waits, with the same meter", async () => {
      for (const state of ["registered", "waiting"] as const) {
        cleanup();
        ipc.meters = [ranBefore()];
        ipc.answer = () => Promise.resolve(look({ state, print: "print-1" }));
        seats();
        await screen.findByText(/^9 calls ·/);
        expect(screen.queryByText(OLDER)).toBeNull();
      }
    });
  });

  it("tells a short hook on every tool and a missing interpreter before the yes", async () => {
    ipc.answer = () =>
      Promise.resolve(look({ event: "before-tool", tools: "any", timeout: 3, missing: "sh" }));
    seats();
    fireEvent.click(await screen.findByRole("button", { name: "Register" }));
    await screen.findByRole("dialog");
    const ask = inDialog();
    expect(await ask.findByText(/It runs around every tool call with under 5 s/)).toBeTruthy();
    expect(ask.getByText(/finds nothing here to run a \.sh script/)).toBeTruthy();
    expect(ask.getByRole("button", { name: "Yes, register" })).toBeTruthy();
  });

  it("tells nothing when the hook is long enough and runs", async () => {
    ipc.answer = () => Promise.resolve(look({ timeout: 20, missing: null }));
    seats();
    fireEvent.click(await screen.findByRole("button", { name: "Register" }));
    await screen.findByRole("dialog");
    const ask = inDialog();
    await ask.findByRole("button", { name: "Yes, register" });
    expect(ask.queryByText(/It runs around every tool call/)).toBeNull();
    expect(ask.queryByText(/finds nothing here to run/)).toBeNull();
  });

  it("tells the missing interpreter only for this computer's seat, not for a distro's", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_look_wsl"
          ? [inHere("claude-code", "Claude Code")]
          : running({ distros: [inDistro("Ubuntu", "waiting")], missing: "sh", timeout: 3 }),
      );
    seats();
    await waitFor(() => screen.getByText(/Ubuntu · WSL/));
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await screen.findByText("Register guard.sh in Ubuntu · WSL");
    expect(inDialog().queryByText(/finds nothing here to run/)).toBeNull();
    expect(inDialog().queryByText(/It runs around every tool call/)).toBeNull();
  });
});

describe("the register dialog when no agent takes the hook", () => {
  const asked = async (here: AgentHook[]) => {
    ipc.answer = () => Promise.resolve(look({ agents: [], here }));
    seats();
    fireEvent.click(await screen.findByRole("button", { name: "Register" }));
    return within(await screen.findByRole("dialog"));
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

describe("where a hook's approved text came from", () => {
  const came = { via: "Claude Code", at: "2026-11-19T10:42:00Z" };

  it("is a fact on the card while the approved text is the proposal's", async () => {
    ipc.answer = () => Promise.resolve(running({ came }));
    seats();
    await waitFor(() => expect(screen.getByText("Came from")).toBeTruthy());
    expect(
      screen.getByText(/An agent's proposal \(Claude Code, the last to change it\)/),
    ).toBeTruthy();
  });

  it("names no one when the proposal carried no name", async () => {
    ipc.answer = () => Promise.resolve(running({ came: { ...came, via: null } }));
    seats();
    await waitFor(() => expect(screen.getByText("Came from")).toBeTruthy());
    expect(screen.queryByText(/the last to change it/)).toBeNull();
    expect(screen.getByText(/An agent's proposal,/)).toBeTruthy();
  });

  it("is no fact once the text came from the person", async () => {
    ipc.answer = () => Promise.resolve(running());
    seats();
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    expect(screen.queryByText("Came from")).toBeNull();
  });

  it("is said again in the register ask, above the script", async () => {
    ipc.answer = () => Promise.resolve(look({ came }));
    seats();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText("It writes in:")).toBeTruthy());
    expect(inDialog().getByText(/An agent's proposal \(Claude Code/)).toBeTruthy();
  });
});
