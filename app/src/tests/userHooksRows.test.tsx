import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentGroups } from "../agentGroups";
import { AGENTS_CHANGED } from "../agentsSync";
import type { Filed, Wired } from "../core";
import { adopt } from "../locales";
import AgentGroupRows from "../ui/AgentGroupRows";
import { TistyOwnRow } from "../ui/TistyOwn";
import type { AgentHook, HookLook, Tried } from "../userHooks";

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
  ...more,
});

const rows = (groups: Partial<AgentGroups>, onNewHook?: () => void) =>
  render(
    <ul>
      <AgentGroupRows
        groups={{ ...GROUPS, ...groups }}
        scope="here"
        sections={{ shut: () => false, turn: () => {} }}
        depth={0}
        step={12}
        paper={(one) => <li key={one.id}>{one.title}</li>}
        skill={() => null}
        rowOf={() => ({})}
        tistySkills={false}
        agents={[]}
        onNewHook={onNewHook}
      />
    </ul>,
  );

const synced = vi.fn();

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
  ipc.answer = () => Promise.resolve(null);
  synced.mockClear();
  window.addEventListener(AGENTS_CHANGED, synced);
});

afterEach(() => {
  window.removeEventListener(AGENTS_CHANGED, synced);
});

describe("Global's Hooks group", () => {
  it("draws the heading with its plus and the person's hooks with Register and Verify", async () => {
    ipc.answer = () => Promise.resolve(look());
    const onNewHook = vi.fn();
    rows({ hooks: [doc("guard")] }, onNewHook);
    expect(screen.getByText("Hooks")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "New hook" }));
    expect(onNewHook).toHaveBeenCalledOnce();
    expect(screen.getByText("guard")).toBeTruthy();
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    expect(sent("agent_hook_look")[0].args).toEqual({ file: "guard" });
    expect((screen.getByRole("button", { name: "Register" }) as HTMLButtonElement).disabled).toBe(
      false,
    );
    expect(screen.getByRole("button", { name: "Verify" })).toBeTruthy();
  });

  it("draws no Hooks heading when there is no plus, no hook and no Tisty hooks", () => {
    rows({});
    expect(screen.queryByText("Hooks")).toBeNull();
  });

  it("keeps Register off for a hook that is for another computer", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "elsewhere" }));
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("For another computer")).toBeTruthy());
    expect((screen.getByRole("button", { name: "Register" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("shows the whole script and the files before the yes and registers the print it looked at", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Register" }));
    await waitFor(() => expect(screen.getByText("It writes in:")).toBeTruthy());
    expect(screen.getByText("Claude Code · /home/claude-code/hooks.json")).toBeTruthy();
    expect(screen.queryByText(/Codex ·/)).toBeNull();
    expect(screen.queryByText(/Cursor ·/)).toBeNull();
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
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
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

  it("takes a registered hook out of the agents from verify, once confirmed", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_unregister" ? look() : look({ state: "registered", kept: true }),
      );
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    expect(sent("agent_hook_unregister")).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({ file: "guard", distro: null });
  });

  it("tells the agents page once that a hook was registered", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "agent_hook_register" ? look({ state: "registered" }) : look());
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(screen.getByText("Not registered here")).toBeTruthy());
    expect(synced).toHaveBeenCalledOnce();
  });

  it("says nothing to the agents page when registering fails", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_hook_register" ? Promise.reject("the file moved") : Promise.resolve(look());
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(screen.getByText(/the file moved/)).toBeTruthy());
    expect(synced).not.toHaveBeenCalled();
  });

  it("warns in verify when the door is shut or the kept script is gone", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "registered", door: false, kept: false }));
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Verify" }));
    await waitFor(() => expect(screen.getByText(/The agents' door is closed/)).toBeTruthy());
    expect(screen.getByText("Its script is no longer here: register it again")).toBeTruthy();
  });
});

const inDistro = (name: string, state: "registered" | "waiting" | "changed") => ({ name, state });

const openVerify = async (index: number) => {
  await waitFor(() =>
    expect(screen.getAllByRole("button", { name: "Verify" }).length).toBeGreaterThan(index),
  );
  fireEvent.click(screen.getAllByRole("button", { name: "Verify" })[index]);
};

describe("a hook in a WSL distro", () => {
  const withDistros = (more: Partial<HookLook> = {}) =>
    look({
      state: "registered",
      kept: true,
      distros: [inDistro("Ubuntu", "waiting"), inDistro("Debian", "registered")],
      ...more,
    });

  it("draws one row per distro with its own state and its own buttons", async () => {
    ipc.answer = () => Promise.resolve(withDistros());
    rows({ hooks: [doc("guard")] });
    await waitFor(() =>
      expect(screen.getByText("Ubuntu · WSL · Not registered there")).toBeTruthy(),
    );
    expect(screen.getByText("Debian · WSL · Registered")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Register" })).toHaveLength(3);
    expect(screen.getAllByRole("button", { name: "Verify" })).toHaveLength(3);
  });

  it("draws no distro row when the look has none", async () => {
    ipc.answer = () => Promise.resolve(look({ state: "registered", kept: true }));
    rows({ hooks: [doc("guard")] });
    await waitFor(() => expect(screen.getByText("Registered")).toBeTruthy());
    expect(screen.queryByText(/WSL/)).toBeNull();
    expect(screen.getAllByRole("button", { name: "Register" })).toHaveLength(1);
  });

  it("asks in the distro's name and registers there with its name", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agent_hook_look_wsl" ? [inHere("claude-code", "Claude Code")] : withDistros(),
      );
    rows({ hooks: [doc("guard")] });
    await waitFor(() => screen.getByText(/Ubuntu · WSL/));
    fireEvent.click(screen.getAllByRole("button", { name: "Register" })[1]);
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
    rows({ hooks: [doc("guard")] });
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
    fireEvent.click(screen.getByRole("button", { name: "Take it out of the agents" }));
    fireEvent.click(screen.getByRole("button", { name: "Yes, take it out" }));
    await waitFor(() => expect(sent("agent_hook_unregister")).toHaveLength(1));
    expect(sent("agent_hook_unregister")[0].args).toEqual({ file: "guard", distro: "Debian" });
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
    rows({ hooks: [doc("guard")] });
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
    rows({ hooks: [doc("guard")] });
    await waitFor(() => screen.getByText(/Ubuntu · WSL/));
    fireEvent.click(screen.getAllByRole("button", { name: "Register" })[1]);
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
    rows({ hooks: [doc("guard")] });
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
