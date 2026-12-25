import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Mounted } from "../api/pluginSheets";

interface Made {
  plugin: { id: string; entry?: string; hears?: readonly string[]; sheet?: unknown };
  methods: Record<string, { permission: string; run: (args: unknown) => Promise<unknown> }>;
  frame: HTMLIFrameElement;
  call: ReturnType<typeof vi.fn>;
  stop: ReturnType<typeof vi.fn>;
  stopped: (fault: boolean) => void;
  lined: (work: Promise<unknown>, method: string) => void;
}
const made = vi.hoisted(() => [] as Made[]);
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
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
  PLUGINS: true,
}));
vi.mock("../api/app", () => ({ copied: vi.fn(async () => undefined) }));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn().mockResolvedValue(undefined),
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (
        into: HTMLElement,
        plugin: Made["plugin"],
        wiring: {
          methods: Made["methods"];
          onStopped: (fault: boolean) => void;
          onLined: Made["lined"];
        },
      ) => {
        const frame = document.createElement("iframe");
        frame.title = plugin.id;
        into.append(frame);
        const call = vi.fn().mockResolvedValue(null);
        const stop = vi.fn(() => frame.remove());
        made.push({
          plugin,
          methods: { ...wiring.methods },
          frame,
          call,
          stop,
          stopped: wiring.onStopped,
          lined: wiring.onLined,
        });
        return { frame, bridge: { call, stop, stopped: false }, stop };
      },
    ),
  };
});

import * as pluginsApi from "../api/plugins";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { DRAFTS, WRITES } from "../plugins/methods";
import PluginSheet, { SheetBorder } from "../plugins/PluginSheet";
import { useSheetHere } from "../plugins/sheets";
import { busy, leftUnsaved, unsettled } from "../saving";

const owner = (over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id: "scribe",
  name: "Scribe",
  hears: ["tasks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    sheets: [{ kind: "diary", entry: "diary.html", layout: "days" }],
  },
  granted: ["ui.sheets-others"],
  ...over,
});

const told = (over: Partial<Mounted["sheet"]> = {}): Mounted["sheet"] => ({
  doc: "doc-1",
  title: "Monday",
  pageOfTitle: "Diary",
  today: "2026-12-21",
  writable: true,
  ...over,
});

const mounted = (over: Partial<Mounted> = {}): Mounted => ({
  plugin: "scribe",
  kind: "diary",
  entry: "diary.html",
  layout: "days",
  sheet: told(),
  ...over,
});

const last = () => made[made.length - 1];
const asked = () => ipc.calls.filter((one) => one.cmd === "plugin_sheet");

beforeEach(() => {
  adopt("en");
  made.length = 0;
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
  setOpen([owner()]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

let here: ReturnType<typeof useSheetHere> | undefined;
function Probe({ file, stamp }: { file?: string; stamp: string }) {
  here = useSheetHere(file, stamp);
  return null;
}

const settle = () => act(() => new Promise<void>((done) => setTimeout(done, 0)));

describe("useSheetHere", () => {
  it("asks nothing and shows nothing while no open plugin offers a sheet", async () => {
    setOpen([owner({ granted: [] })]);
    render(<Probe file="a.md" stamp="1" />);
    await settle();

    expect(asked()).toHaveLength(0);
    expect(here?.mounted).toBeNull();
    expect(here?.waiting).toBe(false);
  });

  it("asks nothing without a document", async () => {
    render(<Probe stamp="1" />);
    await settle();

    expect(asked()).toHaveLength(0);
    expect(here?.waiting).toBe(false);
  });

  it("waits for the answer about the document and then hands over what is mounted", async () => {
    ipc.answer = () => Promise.resolve(mounted());
    render(<Probe file="a.md" stamp="1" />);
    expect(here?.waiting).toBe(true);
    expect(here?.mounted).toBeNull();
    await settle();

    expect(asked()[0].args).toEqual({ file: "a.md" });
    expect(here?.waiting).toBe(false);
    expect(here?.mounted).toEqual(mounted());
  });

  it("asks again when what the answer depends on changes, and not otherwise", async () => {
    ipc.answer = () => Promise.resolve(mounted());
    const view = render(<Probe file="a.md" stamp="1" />);
    await settle();
    view.rerender(<Probe file="a.md" stamp="1" />);
    await settle();
    expect(asked()).toHaveLength(1);

    view.rerender(<Probe file="a.md" stamp="2" />);
    await settle();

    expect(asked()).toHaveLength(2);
  });

  it("keeps what it had on show while another document is asked about", async () => {
    ipc.answer = (_cmd, args) =>
      args.file === "a.md" ? Promise.resolve(mounted()) : new Promise(() => undefined);
    const view = render(<Probe file="a.md" stamp="1" />);
    await settle();

    view.rerender(<Probe file="b.md" stamp="1" />);

    expect(here?.waiting).toBe(true);
    expect(here?.mounted).toBeNull();
    expect(here?.before).toEqual(mounted());
  });

  it("forgets an answer that comes for a document it has left", async () => {
    const pending: Record<string, (one: Mounted | null) => void> = {};
    ipc.answer = (_cmd, args) =>
      new Promise((done) => {
        pending[args.file as string] = done as (one: Mounted | null) => void;
      });
    const view = render(<Probe file="a.md" stamp="1" />);
    view.rerender(<Probe file="b.md" stamp="1" />);

    await act(async () => pending["a.md"](mounted({ kind: "ideas" })));
    expect(here?.mounted).toBeNull();
    expect(here?.waiting).toBe(true);
    await act(async () => pending["b.md"](mounted()));

    expect(here?.mounted?.kind).toBe("diary");
  });

  it("asks again, and lets the sheet go, when the stamp changes and the answer is now none", async () => {
    let answer: Mounted | null = mounted();
    ipc.answer = () => Promise.resolve(answer);
    const view = render(<Probe file="a.md" stamp="a" />);
    await settle();
    expect(here?.mounted).toEqual(mounted());

    answer = null;
    view.rerender(<Probe file="a.md" stamp="b" />);
    await settle();

    expect(asked()).toHaveLength(2);
    expect(here?.mounted).toBeNull();
    expect(here?.waiting).toBe(false);
  });

  it("shows the common page when the answer fails", async () => {
    ipc.answer = () => Promise.reject(new Error("no"));
    render(<Probe file="a.md" stamp="1" />);
    await settle();

    expect(here?.mounted).toBeNull();
    expect(here?.waiting).toBe(false);
  });

  it("turns to the plain page for one document only, and back", async () => {
    ipc.answer = () => Promise.resolve(mounted());
    const view = render(<Probe file="a.md" stamp="1" />);
    await settle();
    expect(here?.plain).toBe(false);

    act(() => here?.turn(true));
    expect(here?.plain).toBe(true);

    view.rerender(<Probe file="b.md" stamp="1" />);
    await settle();
    expect(here?.plain).toBe(false);

    view.rerender(<Probe file="a.md" stamp="1" />);
    await settle();
    expect(here?.plain).toBe(true);
    act(() => here?.turn(false));
    expect(here?.plain).toBe(false);
  });
});

describe("SheetBorder", () => {
  it("names the plugin that shows the sheet and offers the Markdown", () => {
    const onTurn = vi.fn();
    render(<SheetBorder plugin="scribe" plain={false} onTurn={onTurn} />);

    expect(screen.getByText(fill("pluginSheetBy", "Scribe"))).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("pluginSheetPlain") }));
    expect(onTurn).toHaveBeenCalledWith(true);
  });

  it("offers the sheet back, naming the plugin, once it is on the Markdown", () => {
    const onTurn = vi.fn();
    render(<SheetBorder plugin="scribe" plain onTurn={onTurn} />);

    expect(screen.queryByText(fill("pluginSheetBy", "Scribe"))).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: fill("pluginSheetWith", "Scribe") }));
    expect(onTurn).toHaveBeenCalledWith(false);
  });

  it("falls back to the id of a plugin it does not know", () => {
    render(<SheetBorder plugin="ghost" plain={false} onTurn={() => {}} />);

    expect(screen.getByText(fill("pluginSheetBy", "ghost"))).toBeTruthy();
  });
});

describe("PluginSheet", () => {
  it("mounts the plugin's page with its entry, what it hears and what the sheet is told", () => {
    render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />);

    expect(made).toHaveLength(1);
    expect(last().plugin).toEqual({
      id: "scribe",
      page: "sheet",
      entry: "diary.html",
      hears: ["tasks"],
      sheet: told(),
    });
  });

  it("draws nothing for a plugin that is not open", () => {
    setOpen([]);
    const { container } = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    expect(made).toHaveLength(0);
    expect(container.innerHTML).toBe("");
  });

  it("does not call sheet at the first mount, nor when nothing changed", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );
    view.rerender(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    expect(last().call).not.toHaveBeenCalled();
  });

  it("calls sheet again, with what is told now, when the body changes", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    view.rerender(
      <PluginSheet file="monday.md" mounted={mounted()} body="x and more" onFailed={() => {}} />,
    );

    expect(last().call).toHaveBeenCalledTimes(1);
    expect(last().call).toHaveBeenCalledWith("sheet.changed", told(), 2000);
    expect(made).toHaveLength(1);
  });

  it("calls sheet again when what is told changes, without mounting again", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );
    const next = mounted({ sheet: told({ title: "Tuesday", writable: false }) });

    view.rerender(<PluginSheet file="monday.md" mounted={next} body="x" onFailed={() => {}} />);

    expect(last().call).toHaveBeenCalledWith("sheet.changed", next.sheet, 2000);
    expect(made).toHaveLength(1);
  });

  it("does not mount the days again when the document changes", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );
    const next = mounted({ sheet: told({ doc: "doc-2", title: "May" }) });

    view.rerender(<PluginSheet file="monday.md" mounted={next} body="y" onFailed={() => {}} />);

    expect(made).toHaveLength(1);
    expect(last().stop).not.toHaveBeenCalled();
    expect(last().call).toHaveBeenCalledWith("sheet.changed", next.sheet, 2000);
  });

  it("mounts a page of its own again when the document changes", async () => {
    const one = mounted({ kind: "notebook/page", layout: "own" });
    const view = render(
      <PluginSheet file="monday.md" mounted={one} body="x" onFailed={() => {}} />,
    );
    const next = { ...one, sheet: told({ doc: "doc-2" }) };

    view.rerender(<PluginSheet file="monday.md" mounted={next} body="x" onFailed={() => {}} />);

    expect(made).toHaveLength(2);
    expect(made[0].frame.isConnected).toBe(false);
    await waitFor(() => expect(made[0].stop).toHaveBeenCalled());
    expect(made[1].plugin.sheet).toEqual(next.sheet);
  });

  it("keeps a page of its own mounted when only the words of the document change", () => {
    const one = mounted({ kind: "notebook/page", layout: "own" });
    const view = render(
      <PluginSheet file="monday.md" mounted={one} body="x" onFailed={() => {}} />,
    );

    view.rerender(<PluginSheet file="monday.md" mounted={one} body="y" onFailed={() => {}} />);

    expect(made).toHaveLength(1);
    expect(last().call).toHaveBeenCalledTimes(1);
  });

  it("mounts again when the entry or the layout changes", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    view.rerender(
      <PluginSheet
        file="monday.md"
        mounted={mounted({ entry: "b.html" })}
        body="x"
        onFailed={() => {}}
      />,
    );
    view.rerender(
      <PluginSheet
        file="monday.md"
        mounted={mounted({ entry: "b.html", layout: "own" })}
        body="x"
        onFailed={() => {}}
      />,
    );

    expect(made).toHaveLength(3);
  });

  it("takes the height of a sheet by days, and gives one of its own no say in it", () => {
    const days = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );
    expect(last().methods["sheet.resize"].permission).toBe("ui.sheets-others");
    expect(last().frame.className).toContain("block");
    days.unmount();

    render(
      <PluginSheet
        file="monday.md"
        mounted={mounted({ kind: "notebook/page", layout: "own" })}
        body="x"
        onFailed={() => {}}
      />,
    );

    expect(last().methods["sheet.resize"]).toBeUndefined();
    expect(last().frame.className).toContain("h-full");
  });

  it("opens a sheet by days as tall as its page last asked, and another page at its own", async () => {
    const show = (over: Partial<Mounted> = {}) =>
      render(<PluginSheet file="monday.md" mounted={mounted(over)} body="x" onFailed={() => {}} />);
    const first = show({ entry: "tall.html" });
    expect(last().frame.style.height).toBe("");
    await last().methods["sheet.resize"].run({ height: 168 });
    first.unmount();

    const again = show({ entry: "tall.html", sheet: told({ doc: "doc-2" }) });
    expect(last().frame.style.height).toBe("168px");
    await expect(last().methods["sheet.resize"].run({ height: "tall" })).rejects.toThrow();
    again.unmount();

    const once = show({ entry: "tall.html" });
    expect(last().frame.style.height).toBe("168px");
    once.unmount();

    show({ entry: "other.html" });
    expect(last().frame.style.height).toBe("");
  });

  it("asks the lighter permission for the height of a sheet of a kind of the plugin's own name", () => {
    render(
      <PluginSheet
        file="monday.md"
        mounted={mounted({ kind: "scribe/page", layout: "days" })}
        body="x"
        onFailed={() => {}}
      />,
    );

    expect(last().methods["sheet.resize"].permission).toBe("ui.sheets");
  });

  it("says the plugin failed when its page stops with a fault", () => {
    const onFailed = vi.fn();
    render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={onFailed} />);

    last().stopped(true);

    expect(onFailed).toHaveBeenCalledWith("Scribe");
  });

  it("says nothing when its page stops without a fault or after the sheet was left", () => {
    const onFailed = vi.fn();
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={onFailed} />,
    );
    const stopped = last().stopped;

    stopped(false);
    view.unmount();
    stopped(true);

    expect(onFailed).not.toHaveBeenCalled();
  });

  it("calls the latest onFailed, not the one it was mounted with", () => {
    const first = vi.fn();
    const second = vi.fn();
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={first} />,
    );
    view.rerender(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={second} />);

    last().stopped(true);

    expect(first).not.toHaveBeenCalled();
    expect(second).toHaveBeenCalledWith("Scribe");
  });

  it("names its frame for a screen reader, with no label floating over the sheet", () => {
    render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />);

    expect(last().frame.getAttribute("aria-label")).toBe(owner().name);
    expect(last().frame.hasAttribute("title")).toBe(false);
  });

  it("keeps the same frame when the plugins are made anew with the same words", () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    act(() => setOpen([owner(), owner({ id: "gone-soon", name: "Gone" })]));
    act(() => setOpen([owner()]));
    view.rerender(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    expect(made).toHaveLength(1);
    expect(made[0].stop).not.toHaveBeenCalled();
  });

  it("mounts another frame when its print or its permissions change", () => {
    render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />);

    act(() => setOpen([owner({ print: "other-print" })]));
    expect(made).toHaveLength(2);

    act(() =>
      setOpen([owner({ print: "other-print", granted: ["ui.sheets-others", "docs.read"] })]),
    );
    expect(made).toHaveLength(3);

    act(() =>
      setOpen([
        owner({ print: "other-print", granted: ["ui.sheets-others", "docs.read"], hears: [] }),
      ]),
    );
    expect(made).toHaveLength(4);
  });

  it("stops its page when it leaves", async () => {
    const view = render(
      <PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />,
    );

    view.unmount();

    await waitFor(() => expect(last().stop).toHaveBeenCalled());
  });

  it("is asked for the keys it has waiting before Tisty closes, and keeps nobody in", async () => {
    vi.useFakeTimers();
    try {
      render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />);
      last().call.mockReturnValue(new Promise(() => {}));
      const left = vi.fn();
      void leftUnsaved().then(left);
      expect(last().call).toHaveBeenCalledWith("ping", {}, 2_000);
      expect(unsettled()).toBe(true);

      await vi.advanceTimersByTimeAsync(2_100);
      expect(left).toHaveBeenCalledWith(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it("lets its page go after a while, and still holds the document until what it asked ended", async () => {
    vi.useFakeTimers();
    try {
      const view = render(
        <PluginSheet file="slow.md" mounted={mounted()} body="x" onFailed={() => {}} />,
      );
      let ends = () => {};
      last().lined(new Promise<void>((done) => (ends = done)), "docs.append");
      view.unmount();
      const free = vi.fn();
      void busy("slow.md")?.then(free);

      await vi.advanceTimersByTimeAsync(60_000);
      expect(last().stop).toHaveBeenCalled();
      expect(free).not.toHaveBeenCalled();

      ends();
      await vi.advanceTimersByTimeAsync(0);
      expect(free).toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("a sheet left with writes still waiting", () => {
  it.each(Object.keys(WRITES))(
    "lets the document go at once with a %s still waiting",
    async (method) => {
      vi.useFakeTimers();
      try {
        const view = render(
          <PluginSheet file="tasks.md" mounted={mounted()} body="x" onFailed={() => {}} />,
        );
        last().lined(new Promise<void>(() => undefined), method);
        view.unmount();
        const free = vi.fn();
        void busy("tasks.md")?.then(free);

        await vi.advanceTimersByTimeAsync(0);
        expect(free).toHaveBeenCalled();
        expect(last().stop).toHaveBeenCalled();
      } finally {
        vi.useRealTimers();
      }
    },
  );

  it.each([...Object.keys(DRAFTS), "store.set", "store.delete"])(
    "waits for a %s",
    async (method) => {
      vi.useFakeTimers();
      try {
        const view = render(
          <PluginSheet file="words.md" mounted={mounted()} body="x" onFailed={() => {}} />,
        );
        let ends = () => {};
        last().lined(new Promise<void>((done) => (ends = done)), method);
        view.unmount();
        const free = vi.fn();
        void busy("words.md")?.then(free);

        await vi.advanceTimersByTimeAsync(0);
        expect(free).not.toHaveBeenCalled();
        ends();
        await vi.advanceTimersByTimeAsync(0);
        expect(free).toHaveBeenCalled();
      } finally {
        vi.useRealTimers();
      }
    },
  );
});

function Harness({ file }: { file: string }) {
  const sheet = useSheetHere(file, "1");
  const shown = sheet.mounted ?? sheet.before;
  return shown ? (
    <PluginSheet file="monday.md" mounted={shown} body="x" onFailed={() => {}} />
  ) : null;
}

describe("a page by days while the next document is asked about", () => {
  it("keeps the same frame, mounted once, until the answer for the next one comes", async () => {
    const pending: Record<string, (one: Mounted | null) => void> = {};
    ipc.answer = (_cmd, args) =>
      args.file === "a.md"
        ? Promise.resolve(mounted())
        : new Promise((done) => {
            pending[args.file as string] = done as (one: Mounted | null) => void;
          });
    const view = render(<Harness file="a.md" />);
    await settle();
    expect(made).toHaveLength(1);

    view.rerender(<Harness file="b.md" />);
    await settle();
    expect(made).toHaveLength(1);
    expect(made[0].stop).not.toHaveBeenCalled();

    await act(async () => pending["b.md"](mounted({ sheet: told({ doc: "doc-2" }) })));
    expect(made).toHaveLength(1);
    expect(made[0].call).toHaveBeenCalledWith("sheet.changed", told({ doc: "doc-2" }), 2000);
  });
});

describe("a sheet the person only reads", () => {
  const sheet = (more: { reading?: boolean; saved?: number } = {}) => (
    <PluginSheet file="ideas.md" mounted={own()} body="x" onFailed={() => {}} {...more} />
  );
  const own = () => mounted({ layout: "own", kind: "ideas", entry: "ideas.html" });

  it("is told so, and that it writes again once they go back", async () => {
    const view = render(sheet({ reading: true }));
    expect(last().plugin.sheet).toEqual(told({ writable: false }));
    view.rerender(sheet());
    await settle();
    expect(last().call).toHaveBeenCalledWith("sheet.changed", told(), 2000);
  });

  it("still lands what was typed before they turned to reading", async () => {
    const view = render(sheet());
    view.rerender(sheet({ reading: true }));
    await expect(last().methods["sheet.hold"].run({ text: "typed" })).resolves.toBeNull();
    await last().methods["sheet.hold"].run({ text: null });
  });

  it("is told to look again when the window saved what a crash had left", async () => {
    const view = render(sheet());
    view.rerender(sheet({ saved: 1 }));
    await settle();
    expect(last().call).toHaveBeenCalledWith("sheet.changed", told(), 2000);
  });
});

describe("what a sheet leaves unwritten", () => {
  const { pluginCall } = vi.mocked(pluginsApi);
  const own = () => mounted({ layout: "own", kind: "ideas", entry: "ideas.html" });

  it("is written as the plugin's docs.update when the sheet goes", async () => {
    pluginCall.mockResolvedValue({ id: "doc-1", print: "p1", body: { text: "x", cut: false } });
    const view = render(
      <PluginSheet file="ideas.md" mounted={own()} body="x" onFailed={() => {}} />,
    );
    const { methods } = made[made.length - 1];
    await methods["docs.get"].run({ id: "doc-1" });
    await methods["sheet.hold"].run({ text: "typed" });

    view.unmount();

    await waitFor(() =>
      expect(pluginCall).toHaveBeenCalledWith(
        "scribe",
        "docs.update",
        { id: "doc-1", print: "p1", text: "typed" },
        expect.anything(),
      ),
    );
  });

  it("is not taken from a page above the days, where Tisty draws the document", () => {
    render(<PluginSheet file="monday.md" mounted={mounted()} body="x" onFailed={() => {}} />);
    expect(made[made.length - 1].methods["sheet.hold"]).toBeUndefined();
  });
});
