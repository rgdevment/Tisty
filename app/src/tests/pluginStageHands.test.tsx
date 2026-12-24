import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

type Method = { run: (args: unknown) => Promise<unknown> };
const mounts: {
  plugin: { id: string; page?: string; near?: string };
  methods: Record<string, Method>;
  onActed?: () => void;
  frame: HTMLIFrameElement;
}[] = [];

vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (
        into: HTMLElement,
        plugin: { id: string; page?: string; near?: string },
        wiring: { methods: Record<string, Method>; onActed?: () => void },
      ) => {
        const frame = document.createElement("iframe");
        into.append(frame);
        mounts.push({ plugin, methods: wiring.methods, onActed: wiring.onActed, frame });
        const stop = vi.fn(() => frame.remove());
        return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
      },
    ),
  };
});
vi.mock("../api/app", () => ({ copied: vi.fn(async () => undefined) }));
const pluginSave = vi.fn();
const pluginCopy = vi.fn();
vi.mock("../api/plugins", () => ({
  callToken: () => "one",
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn().mockResolvedValue(undefined),
  pluginSave: (...asked: unknown[]) => pluginSave(...asked),
  pluginCopy: (...asked: unknown[]) => pluginCopy(...asked),
}));
const configure = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: configure }));

import { pluginCall } from "../api/plugins";
import { t } from "../locales";
import { setOpen } from "../plugins/host";
import { QUIET_WAIT_MS } from "../plugins/nativeBrain";
import PluginStage, { OPENS_WITHIN_MS } from "../plugins/PluginStage";
import { SETTLES_AFTER_MS } from "../plugins/settling";
import { SEEN_AT_LEAST_MS } from "../plugins/ViewLoading";

const viewer: OpenPlugin = {
  id: "viewer",
  name: "Viewer",
  contributes: {
    commands: [],
    views: [{ id: "main", title: "Main", icon: "puzzle", entry: "ui/view.html" }],
    bars: [],
    blocks: [],
  },
  granted: ["ui.views"],
};

beforeEach(() => {
  mounts.length = 0;
  pluginSave.mockReset().mockResolvedValue({ answer: "done" });
  pluginCopy.mockReset().mockResolvedValue(null);
  setOpen([viewer]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
  configure.mockClear();
  Reflect.deleteProperty(navigator, "userActivation");
});

const acting = (isActive: boolean) =>
  Object.defineProperty(navigator, "userActivation", { configurable: true, value: { isActive } });

const last = () => mounts[mounts.length - 1];

describe("PluginStage hands", () => {
  it("calls onLeave when the view asks to leave", async () => {
    const onLeave = vi.fn();
    const onGone = vi.fn();
    render(<PluginStage plugin="viewer" view="main" onGone={onGone} onLeave={onLeave} />);
    await last()?.methods["ui.leave"].run(undefined);
    expect(onLeave).toHaveBeenCalledTimes(1);
    expect(onGone).not.toHaveBeenCalled();
  });

  it("falls back to onGone when there is no onLeave", async () => {
    const onGone = vi.fn();
    render(<PluginStage plugin="viewer" view="main" onGone={onGone} />);
    await last()?.methods["ui.leave"].run(undefined);
    expect(onGone).toHaveBeenCalledTimes(1);
  });

  it("does not leave once it has unmounted", async () => {
    const onLeave = vi.fn();
    const view = render(
      <PluginStage plugin="viewer" view="main" onGone={() => {}} onLeave={onLeave} />,
    );
    const { methods } = last() ?? { methods: {} };
    view.unmount();
    await methods["ui.leave"].run(undefined);
    expect(onLeave).not.toHaveBeenCalled();
  });

  it("opens the plugin's own settings once for a gesture in its frame, never for one elsewhere", async () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    const open = () => last()?.methods["ui.open"].run({ kind: "settings" });

    acting(true);
    await expect(open()).resolves.toBeNull();
    expect(configure).not.toHaveBeenCalled();

    last()?.onActed?.();
    await open();
    await open();
    expect(configure).toHaveBeenCalledExactlyOnceWith("viewer");
  });

  it("mounts its frame as a view page", () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(last()?.plugin).toMatchObject({ id: "viewer", page: "view" });
  });

  it("opens the plugin's own settings once for a gesture in its frame, never for one elsewhere", async () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    const open = () => last()?.methods["ui.open"].run({ kind: "settings" });

    acting(true);
    await expect(open()).resolves.toBeNull();
    expect(configure).not.toHaveBeenCalled();

    last()?.onActed?.();
    await open();
    await open();
    expect(configure).toHaveBeenCalledExactlyOnceWith("viewer");
  });

  it("passes near in the hello", () => {
    render(<PluginStage plugin="viewer" view="main" near="task-1" onGone={() => {}} />);
    expect(last()?.plugin.near).toBe("task-1");
  });

  it("mounts again when near changes", () => {
    const view = render(<PluginStage plugin="viewer" view="main" near="a" onGone={() => {}} />);
    view.rerender(<PluginStage plugin="viewer" view="main" near="b" onGone={() => {}} />);
    expect(mounts.map((one) => one.plugin.near)).toEqual(["a", "b"]);
  });

  it("does not mount again when only onLeave changes", () => {
    const view = render(
      <PluginStage plugin="viewer" view="main" onGone={() => {}} onLeave={() => {}} />,
    );
    view.rerender(<PluginStage plugin="viewer" view="main" onGone={() => {}} onLeave={() => {}} />);
    expect(mounts).toHaveLength(1);
  });

  it("offers copy under ui.open and leave under ui.views", () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(Object.keys(last()?.methods ?? {})).toEqual(
      expect.arrayContaining(["ui.open", "ui.copy", "ui.leave"]),
    );
  });

  it("names a file a view saves without a name after the plugin", async () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);

    last()?.onActed?.();
    await last()?.methods["ui.save"].run({ kind: "txt", text: "x" });

    expect(pluginSave).toHaveBeenCalledWith("viewer", "Viewer", "txt", [120]);
  });

  it("is denied a save without a press, and once the view is gone", async () => {
    const view = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    const save = () => last()?.methods["ui.save"].run({ kind: "txt", text: "x" });
    await expect(save()).rejects.toMatchObject({ code: "denied" });

    last()?.onActed?.();
    view.unmount();
    await expect(save()).rejects.toMatchObject({ code: "denied" });
    expect(pluginSave).not.toHaveBeenCalled();
  });

  it("copies a view's text once for each gesture in its frame", async () => {
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    const copy = () => last()?.methods["ui.copy"].run({ text: "x" });

    await expect(copy()).rejects.toMatchObject({ code: "denied" });
    last()?.onActed?.();
    await copy();
    await expect(copy()).rejects.toMatchObject({ code: "denied" });
    expect(pluginCopy).toHaveBeenCalledExactlyOnceWith("viewer", { text: "x" });
  });

  it("is denied a copy once the view is gone", async () => {
    const view = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    last()?.onActed?.();
    view.unmount();

    await expect(last()?.methods["ui.copy"].run({ text: "x" })).rejects.toMatchObject({
      code: "denied",
    });
    expect(pluginCopy).not.toHaveBeenCalled();
  });

  it("asks for the brain's network as it opens, and hands it to the view without asking again", async () => {
    vi.mocked(pluginCall).mockClear();
    const network = { nodes: [], edges: [], groups: [] };
    vi.mocked(pluginCall).mockResolvedValueOnce(network);
    setOpen([{ ...viewer, id: "brain", granted: ["ui.views", "links.read"] }]);
    render(<PluginStage plugin="brain" view="main" near="task-1" onGone={() => {}} />);
    const asked = ["brain", "links.getNetwork", { near: "task-1" }, "one"];
    expect(vi.mocked(pluginCall).mock.calls).toEqual([asked]);

    const got = await last()?.methods["links.getNetwork"].run({ near: "task-1" });

    expect(got).toEqual(network);
    expect(pluginCall).toHaveBeenCalledTimes(1);
  });

  it("covers the brain until its view asks for the network, and never without the permission", async () => {
    const brain = { ...viewer, id: "brain" };
    const opening = <p>opening</p>;
    const stage = <PluginStage plugin="brain" view="main" opening={opening} onGone={() => {}} />;
    setOpen([{ ...brain, granted: ["ui.views", "links.read"] }]);
    const view = render(stage);
    expect(view.queryByText("opening")).not.toBeNull();

    await act(async () => {
      await last()?.methods["links.getNetwork"].run({});
    });

    expect(view.queryByText("opening")).toBeNull();
    act(() => setOpen([brain]));
    expect(view.queryByText("opening")).toBeNull();
  });

  it("asks for nothing ahead for another plugin, nor for a brain without the permission", () => {
    vi.mocked(pluginCall).mockClear();
    setOpen([
      { ...viewer, granted: ["ui.views", "links.read"] },
      { ...viewer, id: "brain" },
    ]);
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    render(<PluginStage plugin="brain" view="main" onGone={() => {}} />);
    expect(mounts).toHaveLength(2);
    expect(pluginCall).not.toHaveBeenCalled();
  });

  it("focuses the frame of a view standing in for one of Tisty's own once its page is there", () => {
    const focus = vi.spyOn(HTMLIFrameElement.prototype, "focus");
    render(<PluginStage plugin="viewer" view="main" ownHeader onGone={() => {}} />);
    expect(focus).not.toHaveBeenCalled();
    last()?.frame.dispatchEvent(new Event("load"));
    expect(focus).toHaveBeenCalledTimes(1);
    focus.mockRestore();
  });

  it("takes no focus the person moved elsewhere while that page loaded", () => {
    const focus = vi.spyOn(HTMLIFrameElement.prototype, "focus");
    const finder = document.createElement("input");
    document.body.append(finder);
    render(<PluginStage plugin="viewer" view="main" ownHeader onGone={() => {}} />);
    finder.focus();
    last()?.frame.dispatchEvent(new Event("load"));
    expect(focus).not.toHaveBeenCalled();
    finder.remove();
    focus.mockRestore();
  });

  it("leaves the focus where it was for any other view, so the window's keys still answer", () => {
    const focus = vi.spyOn(HTMLIFrameElement.prototype, "focus");
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(focus).not.toHaveBeenCalled();
    focus.mockRestore();
  });

  it("draws its own header with a title by default", () => {
    const { container } = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(container.querySelector("header")).not.toBeNull();
    expect(container.querySelector("[data-tauri-drag-region]")).toBeNull();
  });

  it("draws only a drag strip with ownHeader", () => {
    const { container } = render(
      <PluginStage plugin="viewer" view="main" ownHeader onGone={() => {}} />,
    );
    expect(container.querySelector("header")).toBeNull();
    expect(container.querySelector("h1")).toBeNull();
    expect(container.querySelector("[data-tauri-drag-region]")).not.toBeNull();
  });
});

describe("what Tisty shows while a view opens", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  const opened = () => {
    const view = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    return { loading: () => view.queryByText(t("viewOpening")) !== null, view };
  };
  const passes = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
  const pageLoads = () => act(() => void last()?.frame.dispatchEvent(new Event("load")));

  it("never shows it for a view that is quick", async () => {
    const { loading } = opened();
    pageLoads();
    await passes(SETTLES_AFTER_MS);
    await passes(QUIET_WAIT_MS * 2);
    expect(loading()).toBe(false);
  });

  it("shows it until the view has read what it asked for, one thing after another", async () => {
    const answers: (() => void)[] = [];
    vi.mocked(pluginCall).mockImplementation(
      () => new Promise((done) => answers.push(() => done({}))),
    );
    const { loading } = opened();
    pageLoads();
    void last()?.methods["tasks.list"].run({});
    await passes(QUIET_WAIT_MS + SEEN_AT_LEAST_MS);
    expect(loading()).toBe(true);

    answers[0]?.();
    await passes(SETTLES_AFTER_MS / 2);
    void last()?.methods["docs.list"].run({});
    await passes(SETTLES_AFTER_MS * 2);
    expect(loading()).toBe(true);

    answers[1]?.();
    await passes(SETTLES_AFTER_MS);
    await passes(1);
    expect(loading()).toBe(false);
    vi.mocked(pluginCall).mockResolvedValue({});
  });

  it("does not blink when the view comes right after it showed", async () => {
    const { loading } = opened();
    await passes(QUIET_WAIT_MS);
    expect(loading()).toBe(true);
    pageLoads();
    await passes(SETTLES_AFTER_MS + 1);
    expect(loading()).toBe(true);
    await passes(SEEN_AT_LEAST_MS);
    expect(loading()).toBe(false);
  });

  it("gives up on a view that never loads, and stays away once it opened", async () => {
    const { loading } = opened();
    await passes(OPENS_WITHIN_MS);
    await passes(1);
    expect(loading()).toBe(false);

    vi.mocked(pluginCall).mockImplementationOnce(() => new Promise(() => {}));
    void last()?.methods["tasks.list"].run({});
    await passes(QUIET_WAIT_MS * 4);
    expect(loading()).toBe(false);
  });

  it("leaves a view that covers itself with its own", async () => {
    const view = render(
      <PluginStage plugin="viewer" view="main" opening={<p>mine</p>} onGone={() => {}} />,
    );
    await passes(QUIET_WAIT_MS * 2);
    expect(view.queryByText(t("viewOpening"))).toBeNull();
  });
});
