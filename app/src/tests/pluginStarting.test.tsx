import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  refuse: false,
  went: undefined as (() => Promise<string[]>) | undefined,
}));
const heard = vi.hoisted(() => new Map<string, boolean>());

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: { id?: string }) => {
    if (cmd.startsWith("plugin_items") || cmd === "plugin_trees") return Promise.resolve([]);
    if (cmd === "plugin_runs") return Promise.resolve([]);
    if (cmd === "officials_went" && ipc.went) return ipc.went();
    ipc.calls.push(args?.id ? `${cmd} ${args.id}` : cmd);
    return ipc.refuse ? Promise.reject({ code: "unwritable" }) : Promise.resolve(null);
  },
}));
vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: vi.fn((_into: HTMLElement, plugin: { id: string }) => {
    ipc.calls.push(`mounted ${plugin.id}`);
    const bridge = {
      call: vi.fn(),
      stop: vi.fn(),
      stopped: false,
      get heard() {
        return heard.get(plugin.id) ?? false;
      },
    };
    return { bridge, loaded: false, stop: vi.fn() };
  }),
}));

import type { PluginFrame } from "../plugins/frame";
import { setOpen, useHosted } from "../plugins/host";
import PluginHost from "../plugins/PluginHost";
import { QUIET_FOR_MS, STARTS_WITHIN_MS, started } from "../plugins/starting";
import { hasWent, seeWent, tellWent, WENT_WITHIN_MS } from "../plugins/went";

const last = () => ipc.calls[ipc.calls.length - 1];
const one = (id: string, commands = true): OpenPlugin => ({
  id,
  name: id,
  granted: ["ui.commands", "ui.views"],
  contributes: {
    commands: commands ? [{ id: "run", title: "Run" }] : [],
    views: [],
    bars: [],
    blocks: [],
  },
});

const seen: boolean[][] = [];
function Watching() {
  seen.push([useHosted().loaded, hasWent("diagrams")]);
  return null;
}

beforeEach(() => {
  seen.length = 0;
  ipc.calls.length = 0;
  ipc.refuse = false;
  heard.clear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
  ipc.went = undefined;
  tellWent([]);
  void seeWent();
  ipc.calls.length = 0;
});

describe("the start of the plugins", () => {
  it("names each plugin on disk before its frame exists, one after another, then says it opened", async () => {
    heard.set("first-one", true).set("second-one", true);
    render(<PluginHost load={async () => [one("first-one"), one("second-one")]} />);

    await waitFor(() => expect(last()).toBe("plugins_opened"));
    expect(ipc.calls).toEqual([
      "plugin_loading first-one",
      "mounted first-one",
      "plugin_loaded",
      "plugin_loading second-one",
      "mounted second-one",
      "plugin_loaded",
      "plugins_opened",
    ]);
  });

  it("is not told open until it is known which the person turned off", async () => {
    let answers = (_: string[]) => {};
    ipc.went = () =>
      new Promise((done) => {
        answers = done;
      });
    void seeWent();
    render(
      <>
        <PluginHost load={async () => []} />
        <Watching />
      </>,
    );
    await new Promise((done) => setTimeout(done, 20));
    expect(ipc.calls).toEqual([]);

    answers(["diagrams"]);
    await waitFor(() => expect(ipc.calls).toEqual(["plugins_opened"]));
    expect(seen).toEqual([
      [false, false],
      [true, true],
    ]);
  });

  it("goes on when that is never answered or fails", async () => {
    for (const lost of [
      () => new Promise<string[]>(() => {}),
      () => Promise.reject(new Error("no")),
    ]) {
      ipc.calls.length = 0;
      ipc.went = lost;
      void seeWent();
      heard.set("first-one", true);
      render(<PluginHost load={async () => [one("first-one")]} />);
      await waitFor(() => expect(last()).toBe("plugins_opened"), { timeout: 2 * WENT_WITHIN_MS });
      expect(ipc.calls).toContain("mounted first-one");
      cleanup();
      setOpen(null);
    }
  });

  it("does not bring the second while the first has not started", async () => {
    render(<PluginHost load={async () => [one("first-one"), one("second-one")]} />);

    await waitFor(() => expect(ipc.calls).toContain("mounted first-one"));
    await new Promise((done) => setTimeout(done, 200));
    expect(ipc.calls).toEqual(["plugin_loading first-one", "mounted first-one"]);

    heard.set("first-one", true).set("second-one", true);
    await waitFor(() => expect(last()).toBe("plugins_opened"));
  });

  it.each([
    ["no plugin is open", async () => []],
    ["the list cannot be read", () => Promise.reject(new Error("gone"))],
    ["none runs out of sight", async () => [one("only-views", false)]],
  ])("says it opened when %s", async (_why, load) => {
    render(<PluginHost load={load} />);

    await waitFor(() => expect(ipc.calls).toEqual(["plugins_opened"]));
  });

  it("says it opened when the window goes away half way, and starts nothing more", async () => {
    const host = render(<PluginHost load={async () => [one("first-one"), one("second-one")]} />);
    await waitFor(() => expect(ipc.calls).toContain("mounted first-one"));

    host.unmount();
    await new Promise((done) => setTimeout(done, 200));

    expect(last()).toBe("plugins_opened");
    expect(ipc.calls).not.toContain("plugin_loading second-one");
  });

  it("runs the plugins all the same when the start cannot be written down", async () => {
    ipc.refuse = true;
    heard.set("first-one", true).set("second-one", true);
    render(<PluginHost load={async () => [one("first-one"), one("second-one")]} />);

    await waitFor(() => expect(ipc.calls).toContain("mounted second-one"));
  });

  it("runs a plugin that joins the list once everything opened", async () => {
    heard.set("late-one", true);
    render(<PluginHost load={async () => []} />);
    await waitFor(() => expect(ipc.calls).toContain("plugins_opened"));

    setOpen([one("late-one")]);

    await waitFor(() => expect(ipc.calls).toContain("mounted late-one"));
  });
});

describe("a frame that started", () => {
  const frame = (over: Partial<PluginFrame["bridge"]> & { loaded?: boolean } = {}) =>
    ({
      loaded: over.loaded ?? false,
      bridge: { heard: false, stopped: false, ...over },
    }) as unknown as PluginFrame;
  const settled = async (frameOf: () => PluginFrame | undefined, after: number) => {
    let done = false;
    void started(frameOf).then(() => {
      done = true;
    });
    await vi.advanceTimersByTimeAsync(after);
    return done;
  };

  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("is one that talked or stopped", async () => {
    expect(await settled(() => frame({ heard: true }), 100)).toBe(true);
    expect(await settled(() => frame({ stopped: true }), 100)).toBe(true);
  });

  it("is one that stayed up a while after its page loaded, though it never talked", async () => {
    expect(await settled(() => frame({ loaded: true }), QUIET_FOR_MS - 100)).toBe(false);
    expect(await settled(() => frame({ loaded: true }), QUIET_FOR_MS + 200)).toBe(true);
  });

  it("is not waited for past the limit", async () => {
    expect(await settled(() => undefined, STARTS_WITHIN_MS - 100)).toBe(false);
    expect(await settled(() => undefined, STARTS_WITHIN_MS + 100)).toBe(true);
  });
});
