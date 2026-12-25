import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Wiring } from "../plugins/bridge";

const mounts = vi.hoisted(() => [] as Wiring[]);
vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: vi.fn((into: HTMLElement, _plugin: unknown, wiring: Wiring) => {
    mounts.push(wiring);
    const frame = document.createElement("iframe");
    into.append(frame);
    const stop = vi.fn(() => frame.remove());
    return { frame, bridge: { call: vi.fn(), stop, stopped: false }, loaded: true, stop };
  }),
}));
const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke }));
const copied = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../api/app", () => ({ copied }));
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: async () => () => {},
}));

import { fill, t } from "../locales";
import { GESTURE_MS } from "../plugins/gesture";
import { setOpen } from "../plugins/host";
import { forgetDeclined } from "../plugins/linkedAsking";
import { forgetNoes } from "../plugins/noes";
import { setOpener } from "../plugins/opening";
import PluginRunning from "../plugins/PluginRunning";
import PluginStage from "../plugins/PluginStage";
import { asksPermissions, forgetRequests } from "../plugins/permissions";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const acme = {
  id: "acme",
  name: "Acme",
  contributes: {
    commands: [],
    views: [{ id: "main", title: "Main", icon: "puzzle", entry: "ui/view.html" }],
    bars: [],
    blocks: [],
  },
  granted: [
    "ui.views",
    "ui.open",
    "ui.copy",
    "linked.read",
    "linked.write",
    "agents.resolve",
    "agents.write",
    "agents.hooks",
    "agents.import",
    "processes.run",
  ],
} as unknown as OpenPlugin;

const TARGET = { pattern: "{home}/a.md", at: "C:/Users/me/a.md", inside: [], approved: false };
const WRITE = {
  kind: "ask",
  ticket: "t",
  print: "p",
  at: "C:/Users/me/a.md",
  title: "A",
  does: "changes",
  lines: [],
  onlyEndings: false,
  endings: false,
};
const CHANGES = { changes: [{ path: "{home}/a.md", do: "write", doc: "d1" }] };
const KEPT = { id: "d1", at: "~/.claude/CLAUDE.md", keep: "file" };
const AGENTS = {
  kind: "agents",
  ticket: "t",
  print: "p",
  does: "applies",
  title: "Voice",
  to: null,
  loses: [],
  loose: [],
  untouched: [],
  everywhere: false,
  rule: null,
  files: [{ ...WRITE, assistant: "Claude" }],
};
const HOOK = {
  kind: "hook",
  ticket: "t",
  print: "p",
  does: "makes",
  name: "a.sh",
  script: "x",
  event: "stop",
  tools: "any",
  seconds: 5,
  agents: ["Claude Code"],
  source: null,
  distro: null,
  came: null,
  needs: null,
  warns: [],
  everywhere: false,
  door: true,
  files: [],
  idle: [],
};
const ENTRY = {
  kind: "entry",
  ticket: "t",
  print: "p",
  does: "takes",
  name: "Claude Code",
  at: "/home/me/a.json",
  raw: "{}",
  script: "/home/me/a.sh",
  codex: false,
};
const TRY = {
  ticket: "t",
  print: "p",
  name: "a.sh",
  with: "sh",
  script: "x",
  lines: 1,
  seconds: 5,
  distro: null,
};
const TOGETHER = {
  kind: "together",
  files: ["a", "b"].map((one) => ({
    ...WRITE,
    path: `{home}/${one}.md`,
    at: `C:/Users/me/${one}.md`,
    ticket: one,
    print: one,
  })),
};
const SCRIPT = {
  ticket: "t",
  print: "p",
  name: "a.sh",
  with: "bash",
  script: "x",
  lines: 1,
  seconds: 5,
};
const LACKS = { by: "person", permission: "docs.read", ask: "settings" };
const LOOKED: Record<string, unknown> = {
  "linked.ask": [TARGET],
  "linked.propose": WRITE,
  "linked.resolve": WRITE,
  "agents.keep": WRITE,
  "agents.setHere": AGENTS,
  "agents.addLead": AGENTS,
  "agents.createRule": AGENTS,
  "agents.copyRule": AGENTS,
  "agents.createSkill": AGENTS,
  "agents.moveSkill": AGENTS,
  "agents.createHook": HOOK,
  "agents.setHook": HOOK,
  "agents.setHookEntry": ENTRY,
  "agents.runHook": TRY,
  "processes.run": SCRIPT,
};

class Watching {
  private readonly tell: (all: object[]) => void;
  constructor(tell: (all: object[]) => void) {
    this.tell = tell;
  }
  observe() {
    this.tell([{ isIntersecting: true, intersectionRatio: 1 }]);
  }
  disconnect() {}
}

let slow = 0;
beforeEach(() => {
  vi.stubGlobal("IntersectionObserver", Watching);
  slow = 0;
  mounts.length = 0;
  copied.mockClear();
  forgetNoes();
  forgetDeclined();
  forgetRequests();
  tauri.invoke.mockReset().mockImplementation(async (cmd: string, args?: { method?: string }) => {
    if (cmd === "plugin_standing") return LACKS;
    if (cmd !== "plugin_call") return null;
    if (slow) await new Promise((done) => setTimeout(done, slow));
    return LOOKED[args?.method ?? ""] ?? {};
  });
  setOpen([acme]);
  setOpener(() => ({
    read: ["tasks.get", "t1"] as const,
    open: vi.fn(),
    address: async () => "tisty://task?id=t1",
  }));
});
afterEach(() => {
  cleanup();
  setOpen(null);
  setOpener(null);
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function shown() {
  const view = render(
    <>
      <PluginStage plugin="acme" view="main" onGone={() => {}} />
      <PluginAsking />
    </>,
  );
  const wiring = mounts[0];
  const methods = { ...wiring.methods, ...asksPermissions("acme", wiring) };
  const call = (method: string, args: unknown = {}, signal?: AbortSignal) =>
    methods[method].run(args, signal);
  return { ...view, call, press: () => wiring.onActed?.() };
}

const wait = (ms: number) => act(() => new Promise((done) => setTimeout(done, ms)));
const reset = () => forgetRequests();
const configured = () => tauri.invoke.mock.calls.filter(([cmd]) => cmd === "plugin_configure");

const QUESTIONS: readonly (readonly [string, unknown])[] = [
  ["linked.ask", {}],
  ["linked.propose", CHANGES],
  ["linked.resolve", { changes: [{ path: "{home}/a.md", keep: "file" }] }],
  ["agents.keep", KEPT],
  ["agents.setHere", { id: "d1", here: true }],
  ["agents.addLead", {}],
  ["agents.createRule", { to: "claude" }],
  ["agents.copyRule", { id: "d1", to: "claude" }],
  ["agents.createSkill", { name: "a", about: "A", to: "claude" }],
  ["agents.moveSkill", { ids: ["d1"], to: "claude" }],
  ["agents.createHook", { kind: "found", key: "k" }],
  ["agents.setHook", { id: "d1", on: true }],
  ["agents.openImport", {}],
  ["agents.setHookEntry", { id: "d1", agent: "claude-code", at: "~/a.json", do: "take" }],
  ["agents.runHook", { id: "d1" }],
  ["processes.run", { name: "a.sh", script: "x" }],
  ["permissions.ask", { method: "docs.read" }],
];

describe.each(QUESTIONS)("%s from a view", (method, args) => {
  const halts: AbortController[] = [];
  const asked = (call: ReturnType<typeof shown>["call"]) => {
    const halt = new AbortController();
    halts.push(halt);
    return call(method, args, halt.signal).catch((why: unknown) => why);
  };
  afterEach(() => {
    act(() => {
      for (const one of halts.splice(0)) one.abort();
    });
  });

  it("asks nothing without a gesture in its frame, whatever the webview says of one elsewhere", async () => {
    Object.defineProperty(navigator, "userActivation", {
      configurable: true,
      value: { isActive: true },
    });
    const { call } = shown();
    await expect(asked(call)).resolves.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
    Reflect.deleteProperty(navigator, "userActivation");
  });

  it("asks nothing for a gesture that is old", async () => {
    const { call, press } = shown();
    press();
    await wait(GESTURE_MS + 20);
    await expect(asked(call)).resolves.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("asks once for a gesture, and not again for the same one", async () => {
    const { call, press } = shown();
    press();
    void asked(call);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halts[0].abort());
    await wait(0);
    expect(screen.queryByRole("dialog")).toBeNull();

    reset();
    await expect(asked(call)).resolves.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("asks for a click whose call came just before it", async () => {
    const { call, press } = shown();
    void asked(call);
    press();
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });
});

describe("a question that takes long to get ready", () => {
  it.each(QUESTIONS.slice(0, 11))(
    "%s still comes up for the click that asked for it",
    async (method, args) => {
      slow = GESTURE_MS + 200;
      const halt = new AbortController();
      const { call, press } = shown();
      press();
      const answered = call(method, args, halt.signal);
      expect(await screen.findByRole("dialog", {}, { timeout: 3000 })).toBeTruthy();
      act(() => halt.abort());
      await answered;
    },
  );
});

describe("a person who says no, or takes their time", () => {
  const say = async (word: "pluginWriteNo" | "pluginWriteYes" | "pluginRunYes") => {
    await wait(SETTLES_MS + 50);
    await userEvent.click(screen.getByRole("button", { name: t(word) }));
  };

  it("leaves no other gesture of that frame once they say no", async () => {
    const { call, press } = shown();
    press();
    const answered = call("linked.propose", CHANGES);
    await screen.findByRole("dialog");
    press();
    await say("pluginWriteNo");
    await answered;

    await call("ui.copy", { task: "t1" });
    expect(copied).not.toHaveBeenCalled();
    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
  });

  it("brings one more question after a yes that took longer than a click lasts, and no third", async () => {
    const { call, press } = shown();
    press();
    const first = call("linked.propose", CHANGES);
    await screen.findByRole("dialog");
    await wait(GESTURE_MS + 50);
    await say("pluginWriteYes");
    await first;

    const halt = new AbortController();
    const second = call("processes.run", {}, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await second;
    await expect(call("linked.propose", CHANGES)).rejects.toMatchObject({ code: "denied" });
  });

  it("brings one more question after a script that ran longer than a click lasts, and nothing else", async () => {
    const { call, press } = shown();
    tauri.invoke.mockImplementation(async (cmd: string, args?: { method?: string }) => {
      if (cmd === "plugin_call") return LOOKED[args?.method ?? ""] ?? {};
      if (cmd !== "plugin_process_yes") return null;
      await new Promise((done) => setTimeout(done, GESTURE_MS + 200));
      return { code: 0, said: "", timedOut: false, tookMs: GESTURE_MS + 200 };
    });
    press();
    const first = call("processes.run");
    await screen.findByRole("dialog");
    await say("pluginRunYes");
    await expect(first).resolves.toMatchObject({ answer: "done" });
    await call("ui.copy", { task: "t1" });
    await call("ui.open", { kind: "settings" });
    expect(copied).not.toHaveBeenCalled();
    expect(configured()).toHaveLength(0);

    const halt = new AbortController();
    const second = call("processes.run", {}, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await second;
    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
  });

  it("brings no question once the person left the view while a script ran", async () => {
    const { call, press, unmount } = shown();
    let end = (_said: unknown) => {};
    tauri.invoke.mockImplementation(async (cmd: string, args?: { method?: string }) => {
      if (cmd === "plugin_call") return LOOKED[args?.method ?? ""] ?? {};
      return cmd === "plugin_process_yes" ? new Promise((done) => (end = done)) : null;
    });
    press();
    const first = call("processes.run");
    await screen.findByRole("dialog");
    await say("pluginRunYes");
    unmount();
    render(<PluginAsking />);
    end({ code: 0, said: "", timedOut: false, tookMs: 10 });
    await first;

    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("brings no question after a script that was cut short", async () => {
    const { call, press } = shown();
    tauri.invoke.mockImplementation(async (cmd: string, args?: { method?: string }) => {
      if (cmd === "plugin_call") return LOOKED[args?.method ?? ""] ?? {};
      return cmd === "plugin_process_yes"
        ? { code: null, said: "", timedOut: false, tookMs: 10 }
        : null;
    });
    press();
    const first = call("processes.run");
    await screen.findByRole("dialog");
    await say("pluginRunYes");
    await expect(first).resolves.toMatchObject({ answer: "done", code: null });

    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("brings no question after a script the person stopped", async () => {
    const { call, press } = shown();
    let cut = () => {};
    tauri.invoke.mockImplementation(async (cmd: string, args?: { method?: string }) => {
      if (cmd === "plugin_call") return LOOKED[args?.method ?? ""] ?? {};
      if (cmd === "plugin_runs")
        return [{ run: "R1", plugin: "acme", name: "Acme", script: "a.sh" }];
      if (cmd === "plugin_run_stop") return cut();
      if (cmd !== "plugin_process_yes") return null;
      await new Promise<void>((done) => {
        cut = done;
      });
      return { code: null, said: "", timedOut: false, tookMs: 10 };
    });
    press();
    const first = call("processes.run");
    await screen.findByRole("dialog");
    await say("pluginRunYes");
    render(<PluginRunning />);
    await userEvent.click(
      await screen.findByRole("button", { name: fill("pluginRunningStopThis", "a.sh", "Acme") }),
    );
    expect(tauri.invoke).toHaveBeenCalledWith("plugin_run_stop", { run: "R1" });
    await expect(first).resolves.toMatchObject({ answer: "done", code: null });

    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("has one question open at a time, however many clicks there were", async () => {
    const { call, press } = shown();
    const halt = new AbortController();
    press();
    const first = call("linked.propose", CHANGES, halt.signal);
    await screen.findByRole("dialog");
    press();
    await expect(call("processes.run")).rejects.toMatchObject({ code: "busy" });
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
    act(() => halt.abort());
    await first;
  });
});

describe("copying a link from a view", () => {
  const copy = (call: ReturnType<typeof shown>["call"]) => call("ui.copy", { task: "t1" });

  it("copies once for a click, and nothing for none, an old one or the same one", async () => {
    const { call, press } = shown();
    await copy(call);
    expect(copied).not.toHaveBeenCalled();

    press();
    await copy(call);
    await copy(call);
    expect(copied).toHaveBeenCalledExactlyOnceWith("tisty://task?id=t1");

    press();
    await wait(GESTURE_MS + 20);
    await copy(call);
    expect(copied).toHaveBeenCalledOnce();
  });

  it("copies when reading it first takes longer than the click lasts", async () => {
    slow = GESTURE_MS + 200;
    const { call, press } = shown();
    press();
    await copy(call);
    expect(copied).toHaveBeenCalledOnce();
  });

  it("spends the click on what cannot be read, so nothing tells whether it exists", async () => {
    const { call, press } = shown();
    tauri.invoke.mockRejectedValueOnce("missing");
    press();
    await copy(call);
    await copy(call);
    expect(copied).not.toHaveBeenCalled();
  });

  it("copies nothing once the person left the view", async () => {
    const { call, press, unmount } = shown();
    press();
    unmount();
    await copy(call);
    expect(copied).not.toHaveBeenCalled();
  });
});

describe("one click that does two things", () => {
  const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

  it("goes on to propose when all the files it asked for were approved already", async () => {
    const { call, press } = shown();
    LOOKED["linked.ask"] = [{ ...TARGET, approved: true }];
    const halt = new AbortController();
    press();
    await call("linked.ask");
    const answered = call("linked.propose", CHANGES, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await answered;
    LOOKED["linked.ask"] = [TARGET];
  });

  it("goes on to what it lacked after a yes to ask for it", async () => {
    const { call, press } = shown();
    press();
    const first = call("permissions.ask", { method: "linked.propose" });
    await screen.findByRole("dialog");
    await wait(SETTLES_MS + 50);
    await userEvent.click(button("pluginNeedsGrantGo"));
    await first;

    const halt = new AbortController();
    const second = call("linked.propose", CHANGES, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await second;
  });

  it.each(["pluginWriteYes", "pluginWriteNo"] as const)(
    "neither copies nor opens its settings after %s",
    async (word) => {
      const { call, press } = shown();
      press();
      const answered = call("linked.propose", CHANGES);
      await screen.findByRole("dialog");
      await wait(SETTLES_MS + 50);
      await userEvent.click(button(word));
      await answered;

      await call("ui.copy", { task: "t1" });
      await call("ui.open", { kind: "settings" });
      expect(copied).not.toHaveBeenCalled();
      expect(configured()).toEqual([]);
    },
  );

  it("goes on after a yes, which is the person's hand too, and never after a no", async () => {
    const { call, press } = shown();
    press();
    const first = call("linked.propose", CHANGES);
    await screen.findByRole("dialog");
    await wait(SETTLES_MS + 50);
    await userEvent.click(button("pluginWriteYes"));
    await expect(first).resolves.toMatchObject({ answer: "done" });

    const second = call("linked.propose", CHANGES);
    await screen.findByRole("dialog");
    await wait(SETTLES_MS + 50);
    await userEvent.click(button("pluginWriteNo"));
    await expect(second).resolves.toMatchObject({ answer: "declined" });

    await expect(call("processes.run")).rejects.toMatchObject({ code: "denied" });
    expect(configured()).toEqual([]);
  });
});

describe("several files in one question", () => {
  const two = { changes: ["a", "b"].map((one) => ({ path: `{home}/${one}.md`, do: "remove" })) };
  const proposing = (looked: unknown) => {
    LOOKED["linked.propose"] = looked;
  };
  afterEach(() => proposing(WRITE));

  it("spends one gesture however many files there are, and its yes brings one more question", async () => {
    proposing(TOGETHER);
    const { call, press } = shown();
    press();
    const answered = call("linked.propose", two);
    await screen.findByRole("dialog");
    await wait(SETTLES_MS + 50);
    await userEvent.click(
      screen.getByRole("button", { name: fill("pluginTogetherYes", String(two.changes.length)) }),
    );
    await expect(answered).resolves.toMatchObject({ answer: "done" });

    const halt = new AbortController();
    const second = call("agents.keep", KEPT, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await second;
    await expect(call("linked.propose", two)).rejects.toMatchObject({ code: "denied" });
  });

  it("leaves no gesture after a no to all of them", async () => {
    proposing(TOGETHER);
    const { call, press } = shown();
    press();
    const answered = call("linked.propose", two);
    await screen.findByRole("dialog");
    press();
    await wait(SETTLES_MS + 50);
    await userEvent.click(screen.getByRole("button", { name: t("pluginWriteNo") }));
    await expect(answered).resolves.toMatchObject({ answer: "declined" });

    await expect(call("agents.keep", KEPT)).rejects.toMatchObject({ code: "denied" });
  });

  it("keeps the gesture when every file was already as proposed", async () => {
    proposing({
      kind: "together",
      files: two.changes.map(({ path }) => ({ path, kind: "settled" })),
    });
    const { call, press } = shown();
    press();
    await expect(call("linked.propose", two)).resolves.toMatchObject({ answer: "done" });

    const halt = new AbortController();
    const next = call("agents.keep", KEPT, halt.signal);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await next;
  });
});
