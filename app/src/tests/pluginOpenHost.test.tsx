import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const wirings = new Map<
  string,
  { methods: Record<string, { run: (a: unknown, b?: never) => Promise<unknown> }> }
>();
const calls = new Map<string, ReturnType<typeof vi.fn>>();

vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: () => Promise.resolve(),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
}));
const configure = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: configure }));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string }, wiring: never) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const call = vi.fn();
      wirings.set(plugin.id, wiring);
      calls.set(plugin.id, call);
      const stop = vi.fn();
      return { frame, bridge: { call, stop, stopped: false, heard: true }, stop };
    }),
  };
});

import { runCommand, setOpen } from "../plugins/host";
import type { Thing } from "../plugins/opening";
import PluginHost from "../plugins/PluginHost";
import { providerOf } from "../plugins/providing";

const NONE = { commands: [], views: [], bars: [], blocks: [] };

const one: OpenPlugin = {
  id: "with-commands",
  name: "Name",
  contributes: {
    commands: [{ id: "run", title: "Run" }],
    views: [],
    bars: [],
    blocks: [],
  },
  granted: ["ui.commands", "ui.open"],
};

beforeEach(() => {
  wirings.clear();
  calls.clear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

const open = () => wirings.get("with-commands")?.methods["ui.open"];

describe("PluginHost sharing", () => {
  it("runs a plugin that shares out of sight, so it can be asked, and lets it go with the host", async () => {
    const sender = { ...one, id: "sender-plugin", contributes: NONE, granted: ["share.provider"] };
    const idle = { ...one, id: "idle-plugin", contributes: NONE, granted: [] };
    render(<PluginHost load={() => Promise.resolve([sender, idle])} />);
    await waitFor(() => expect(providerOf("sender-plugin")).toBeDefined());
    expect(providerOf("idle-plugin")).toBeUndefined();
    cleanup();
    expect(providerOf("sender-plugin")).toBeUndefined();
  });
});

describe("PluginHost ui.open", () => {
  it("honours it only while a command of that plugin runs", async () => {
    const opened = vi.fn();
    const onOpen = (asked: Thing) => ({
      read: [asked.kind === "task" ? "tasks.get" : "docs.get", asked.id] as const,
      open: () => opened(asked),
    });
    render(<PluginHost load={() => Promise.resolve([one])} onOpen={onOpen} />);
    await waitFor(() => expect(open()).toBeDefined());

    await expect(open()?.run({ kind: "task", id: "t1" })).resolves.toBeNull();
    expect(opened).not.toHaveBeenCalled();

    let finish: (v: unknown) => void = () => {};
    calls.get("with-commands")?.mockReturnValue(new Promise((done) => (finish = done)));
    const running = runCommand("with-commands", { command: "run" });
    await expect(open()?.run({ kind: "task", id: "t1" })).resolves.toBeNull();
    expect(opened).toHaveBeenCalledTimes(1);
    expect(opened).toHaveBeenCalledWith({ kind: "task", id: "t1" });

    await expect(open()?.run({ kind: "doc", id: "d1" })).resolves.toBeNull();
    expect(opened).toHaveBeenLastCalledWith({ kind: "doc", id: "d1" });

    finish("done");
    await running;
    await expect(open()?.run({ kind: "task", id: "t2" })).resolves.toBeNull();
    expect(opened).toHaveBeenCalledTimes(2);
  });

  it("opens its own settings once for each command the person runs", async () => {
    render(<PluginHost load={() => Promise.resolve([one])} />);
    await waitFor(() => expect(open()).toBeDefined());
    const asks = () => open()?.run({ kind: "settings" });
    await asks();
    expect(configure).not.toHaveBeenCalled();

    calls.get("with-commands")?.mockImplementation(async () => {
      await asks();
      await asks();
    });
    await runCommand("with-commands", { command: "run" });
    expect(configure).toHaveBeenCalledExactlyOnceWith("with-commands");

    calls.get("with-commands")?.mockResolvedValue(null);
    await runCommand("with-commands", { command: "run" });
    await asks();
    expect(configure).toHaveBeenCalledOnce();
  });

  it("does not open when the command ends while reading", async () => {
    const opened = vi.fn();
    const onOpen = (asked: Thing) => ({
      read: [asked.kind === "task" ? "tasks.get" : "docs.get", asked.id] as const,
      open: () => opened(asked),
    });
    render(<PluginHost load={() => Promise.resolve([one])} onOpen={onOpen} />);
    await waitFor(() => expect(open()).toBeDefined());
    const { pluginCall } = await import("../api/plugins");
    let finish: (v: unknown) => void = () => {};
    calls.get("with-commands")?.mockReturnValue(new Promise((done) => (finish = done)));
    const running = runCommand("with-commands", { command: "run" });
    vi.mocked(pluginCall).mockImplementationOnce(async () => {
      finish("done");
      await running;
      return {};
    });
    await open()?.run({ kind: "task", id: "t1" });
    expect(opened).not.toHaveBeenCalled();
  });
});

describe("PluginHost groups", () => {
  const linked: OpenPlugin = { ...one, granted: ["ui.commands", "links.read"] };
  const network = () => wirings.get("with-commands")?.methods["links.getNetwork"];

  it("gives a links.getNetwork answer the groups the prop says, and none after it unmounts", async () => {
    const { pluginCall } = await import("../api/plugins");
    const answer = { nodes: [{ id: "n", group: "f1" }], edges: [] };
    vi.mocked(pluginCall).mockResolvedValue(answer);
    let now = [{ id: "f1", name: "Work", color: null, agents: false }];
    const shown = render(<PluginHost load={() => Promise.resolve([linked])} groups={() => now} />);
    await waitFor(() => expect(network()).toBeDefined());

    await expect(network()?.run({})).resolves.toEqual({
      ...answer,
      groups: [{ id: "f1", name: "Work", color: null, agents: false }],
    });
    now = [{ id: "f1", name: "Renamed", color: null, agents: false }];
    await expect(network()?.run({})).resolves.toMatchObject({
      groups: [{ id: "f1", name: "Renamed", color: null, agents: false }],
    });

    const run = network()?.run;
    shown.unmount();
    await expect(run?.({})).resolves.toEqual({ ...answer, groups: [] });
    vi.mocked(pluginCall).mockResolvedValue({});
  });
});
