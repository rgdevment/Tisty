import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { PluginView } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

type Method = { run: (args: unknown) => Promise<unknown> };
const mounts: {
  plugin: { id: string; page?: string; near?: string };
  methods: Record<string, Method>;
  onActed?: () => void;
  onStopped?: (fault?: string) => void;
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
        wiring: Pick<(typeof mounts)[number], "methods" | "onActed" | "onStopped">,
      ) => {
        const frame = document.createElement("iframe");
        into.append(frame);
        mounts.push({ plugin, ...wiring, frame });
        const stop = vi.fn(() => frame.remove());
        return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
      },
    ),
  };
});
vi.mock("../api/app", () => ({ copied: vi.fn(async () => undefined) }));
const pluginSave = vi.fn();
const pluginCopy = vi.fn();
const pluginSees = vi.fn();
vi.mock("../api/plugins", () => ({
  callToken: () => "one",
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn().mockResolvedValue(undefined),
  pluginSave: (...asked: unknown[]) => pluginSave(...asked),
  pluginCopy: (...asked: unknown[]) => pluginCopy(...asked),
  pluginSees: (...asked: unknown[]) => pluginSees(...asked),
}));
const configure = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: configure }));

import { pluginCall } from "../api/plugins";
import { fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import PluginStage, { OPENS_WITHIN_MS } from "../plugins/PluginStage";
import { SETTLES_AFTER_MS } from "../plugins/settling";
import { SEEN_AT_LEAST_MS } from "../plugins/ViewLoading";
import { QUIET_WAIT_MS } from "../plugins/whereabouts";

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
  pluginSees.mockReset().mockResolvedValue({ by: { viewer: null } });
  setOpen([viewer]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
  configure.mockClear();
  Reflect.deleteProperty(navigator, "userActivation");
});

const asking = (more: Partial<PluginView>, granted = ["ui.views", "links.read", "store.own"]) => ({
  ...viewer,
  granted,
  contributes: { ...viewer.contributes, views: [{ ...viewer.contributes.views[0], ...more }] },
});

const acting = (isActive: boolean) =>
  Object.defineProperty(navigator, "userActivation", { configurable: true, value: { isActive } });

const last = () => mounts[mounts.length - 1];

describe("a view Tisty stopped", () => {
  it("says so in its place and opens again when the person asks", () => {
    render(<PluginStage plugin="viewer" view="main" onGone={vi.fn()} />);
    act(() => last().onStopped?.("navigated"));
    expect(screen.getByRole("alert").textContent).toContain("Viewer stopped");
    expect(last().frame.closest(".hidden")).not.toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Open it again" }));

    expect(mounts).toHaveLength(2);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(last().frame.closest(".hidden")).toBeNull();
  });

  it("says nothing of one let go with no fault", () => {
    render(<PluginStage plugin="viewer" view="main" onGone={vi.fn()} />);
    act(() => last().onStopped?.());
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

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

  it.each(["task", "doc"])("passes near in the hello when its plugin reads that %s", async (at) => {
    pluginSees.mockImplementation(async (asked: string) => ({
      by: asked === at ? { viewer: null } : {},
    }));
    render(<PluginStage plugin="viewer" view="main" near="one" onGone={() => {}} />);
    await act(async () => {});
    expect(mounts.map((one) => one.plugin.near)).toEqual(["one"]);
  });

  it("opens with no near what its plugin may not read, or what nobody could tell", async () => {
    const answers = [async () => ({ by: { other: null } }), () => Promise.reject(new Error("no"))];
    for (const [at, answer] of answers.entries()) {
      pluginSees.mockImplementation(answer);
      render(<PluginStage plugin="viewer" view="main" near={`n${at}`} onGone={() => {}} />);
      await act(async () => {});
    }
    expect(mounts.map((one) => one.plugin.near)).toEqual([undefined, undefined]);
  });

  it("mounts again when near changes", async () => {
    const view = render(<PluginStage plugin="viewer" view="main" near="a" onGone={() => {}} />);
    await act(async () => {});
    view.rerender(<PluginStage plugin="viewer" view="main" near="b" onGone={() => {}} />);
    await act(async () => {});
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

  it("asks ahead for what the view of any plugin says, and hands it over without asking again", async () => {
    vi.mocked(pluginCall).mockClear();
    const network = { nodes: [], edges: [], groups: [] };
    vi.mocked(pluginCall).mockResolvedValueOnce(network);
    setOpen([asking({ ahead: [{ method: "links.getNetwork" }] })]);
    render(<PluginStage plugin="viewer" view="main" near="task-1" onGone={() => {}} />);
    await act(async () => {});
    const asked = ["viewer", "links.getNetwork", { near: "task-1" }, "one"];
    expect(vi.mocked(pluginCall).mock.calls).toEqual([asked]);

    const got = await last()?.methods["links.getNetwork"].run({ near: "task-1" });

    expect(got).toEqual(network);
    expect(pluginCall).toHaveBeenCalledTimes(1);
  });

  it("covers any view that asks for it until its page has asked for all of it", async () => {
    setOpen([
      asking({
        opening: "until-asked",
        ahead: [{ method: "links.getNetwork" }, { method: "store.get", args: { key: "sift" } }],
      }),
    ]);
    const view = render(<PluginStage plugin="viewer" view="main" waited onGone={() => {}} />);
    const covered = () => view.queryByText(t("viewOpening")) !== null;
    expect(covered()).toBe(true);

    await act(async () => void (await last()?.methods["links.getNetwork"].run({})));
    expect(covered()).toBe(true);
    await act(async () => void (await last()?.methods["store.get"].run({ key: "sift" })));
    expect(covered()).toBe(false);
  });

  it("asks ahead for nothing the person did not allow, nor for a view that does not say it", () => {
    vi.mocked(pluginCall).mockClear();
    setOpen([{ ...asking({ ahead: [{ method: "links.getNetwork" }] }), granted: ["ui.views"] }]);
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    setOpen([asking({})]);
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(pluginCall).not.toHaveBeenCalled();
  });

  it("focuses the frame of a view standing in for one of Tisty's own once its page is there", () => {
    const focus = vi.spyOn(HTMLIFrameElement.prototype, "focus");
    setOpen([asking({ header: "own" })]);
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(focus).not.toHaveBeenCalled();
    last()?.frame.dispatchEvent(new Event("load"));
    expect(focus).toHaveBeenCalledTimes(1);
    focus.mockRestore();
  });

  it("takes no focus the person moved elsewhere while that page loaded", () => {
    const focus = vi.spyOn(HTMLIFrameElement.prototype, "focus");
    const finder = document.createElement("input");
    document.body.append(finder);
    setOpen([asking({ header: "own" })]);
    render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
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

  it("draws only a drag strip, over the page, for a view with its own header", () => {
    setOpen([asking({ header: "own" })]);
    const { container } = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(container.querySelector("[data-tauri-drag-region]")?.className).toContain("z-10");
    expect(container.querySelector("header")).toBeNull();
    expect(container.querySelector("h1")).toBeNull();
    expect(container.querySelector("[data-tauri-drag-region]")).not.toBeNull();
  });

  it.each([undefined, "loose", "listed", "reviewed"] as const)(
    "says on that strip whose the view is when it came as %s, still covered too",
    (provenance) => {
      const ahead = [{ method: "links.getNetwork" as const }];
      setOpen([{ ...asking({ header: "own", opening: "until-asked", ahead }), provenance }]);
      const { container } = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
      expect(container.querySelector("[data-tauri-drag-region]")?.textContent).toBe(
        fill("pluginSheetBy", viewer.name),
      );
    },
  );

  it("says nothing on that strip of an official, by where it came from and not by its name", () => {
    setOpen([{ ...asking({ header: "own" }), provenance: "reviewedToChangeTisty" }]);
    const { container } = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    expect(container.querySelector("[data-tauri-drag-region]")?.textContent).toBe("");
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

  it("leaves alone a view that paints its own", async () => {
    setOpen([asking({ opening: "own" })]);
    const view = render(<PluginStage plugin="viewer" view="main" onGone={() => {}} />);
    await passes(QUIET_WAIT_MS * 2);
    expect(view.queryByText(t("viewOpening"))).toBeNull();
  });
});
