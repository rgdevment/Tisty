import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MountedCard } from "../api/pluginCards";
import type { Contributes, OpenPlugin } from "../api/pluginOpened";
import type { Mounted } from "../api/pluginSheets";

const ipc = vi.hoisted(() => ({
  call: vi.fn(),
  cancel: vi.fn(),
  failed: vi.fn(),
  open: vi.fn(),
  forgot: vi.fn(async () => undefined),
}));
const ports = vi.hoisted(() => [] as MessagePort[]);

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
}));
vi.mock("../api/plugins", async (original) => ({
  ...(await original<typeof import("../api/plugins")>()),
  callToken: () => "token",
  pluginCall: ipc.call,
  pluginCancel: ipc.cancel,
  pluginFailed: ipc.failed,
  pluginItemsForget: ipc.forgot,
  pluginWorked: vi.fn(async () => undefined),
  pluginsOpen: ipc.open,
}));
const SYSTEMS = {
  windows: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
  mac: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
  linux: "Mozilla/5.0 (X11; Linux x86_64)",
};

const fakeFrames = async (original: <T>() => Promise<T>) => {
  const real = await original<typeof import("../plugins/frame")>();
  const { openBridge } = await import("../plugins/bridge");
  return {
    ...real,
    mountPlugin: (into: HTMLElement, plugin: { id: string; entry?: string }, wiring: never) => {
      const frame = into.ownerDocument.createElement("iframe");
      frame.src = real.pluginAddress(plugin.id, plugin.entry);
      into.append(frame);
      const { port1, port2 } = new MessageChannel();
      const bridge = openBridge(port1, wiring);
      ports.push(port2);
      return {
        frame,
        bridge,
        loaded: true,
        stop: () => {
          bridge.stop();
          frame.remove();
        },
      };
    },
  };
};

// The system is read and the homes are kept as the modules load, so each test loads its own.
const on = async (system: keyof typeof SYSTEMS) => {
  vi.resetModules();
  vi.doMock("../plugins/frame", fakeFrames);
  const told = vi.spyOn(navigator, "userAgent", "get").mockReturnValue(SYSTEMS[system]);
  try {
    return {
      host: await import("../plugins/host"),
      health: await import("../plugins/health"),
      onDemand: await import("../plugins/onDemand"),
      frame: await import("../plugins/frame"),
      blocks: await import("../plugins/blocks"),
      saving: await import("../saving"),
      PluginSheet: (await import("../plugins/PluginSheet")).default,
      PluginCard: (await import("../plugins/PluginCard")).default,
      PluginHost: (await import("../plugins/PluginHost")).default,
    };
  } finally {
    told.mockRestore();
  }
};

const nothing: Contributes = { commands: [], views: [], bars: [], blocks: [] };

const community = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: id,
  contributes: nothing,
  granted: [],
  ...over,
});
const own = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin =>
  ({ ...community(id, over), together: true }) as OpenPlugin;

const SHARED = "http://tisty-plugin.localhost";
const alone = (id: string) => `http://tisty-plugin.${id}.addons.localhost`;
const movedTo = (id: string) =>
  new RegExp(`^http://tisty-plugin\\.(\\d+)\\.${id}\\.addons\\.localhost/${id}/index\\.html$`);

const srcs = (root: ParentNode = document) =>
  [...root.querySelectorAll("iframe")].map((one) => one.src);

beforeEach(() => {
  ports.length = 0;
  ipc.call.mockReset().mockResolvedValue({});
  ipc.cancel.mockReset().mockResolvedValue(undefined);
  ipc.failed.mockReset().mockResolvedValue("again");
  ipc.open.mockReset().mockResolvedValue([]);
  ipc.forgot.mockClear();
});

afterEach(() => {
  vi.useRealTimers();
  cleanup();
  document.body.innerHTML = "";
});

describe("where a plugin's frames load", () => {
  it("is a place of its own for a community plugin, and the shared address for Tisty's own", async () => {
    const { host, frame } = await on("windows");
    host.setOpen([community("kanban"), own("brainsty"), own("agents")]);

    expect(frame.pluginAddress("kanban")).toBe(`${alone("kanban")}/kanban/index.html`);
    expect(frame.pluginAddress("brainsty")).toBe(`${SHARED}/brainsty/index.html`);
    expect(frame.pluginAddress("agents", "ui/a.html")).toBe(`${SHARED}/agents/ui/a.html`);
    expect(frame.PLUGIN_ORIGIN).toBe(SHARED);
  });

  it("is a place of its own for an id that is not in the open list", async () => {
    const { frame } = await on("windows");
    expect(frame.pluginAddress("ghost")).toBe(`${alone("ghost")}/ghost/index.html`);
  });

  it.each(["kanban", "brainsty"])(
    "changes each time %s is stopped and opened again",
    async (id) => {
      const { host, health, frame } = await on("windows");
      const all = [community("kanban"), own("brainsty")];
      const seen = [];
      for (let turn = 0; turn < 3; turn += 1) {
        host.setOpen(all);
        seen.push(frame.pluginAddress(id));
        health.letGo(id);
      }
      host.setOpen(all);
      seen.push(frame.pluginAddress(id));

      expect(new Set(seen).size).toBe(4);
      for (const moved of seen.slice(1)) expect(moved).toMatch(movedTo(id));
    },
  );

  it("changes when Rust puts a stopped plugin back", async () => {
    const { host, health, frame } = await on("windows");
    const all = [community("kanban"), own("brainsty")];
    host.setOpen(all);
    health.held("kanban", () => {});
    ipc.failed.mockResolvedValue("restored");
    ipc.open.mockResolvedValue(all);

    await health.failed("kanban", "unreadable");

    expect(frame.pluginAddress("kanban")).toMatch(movedTo("kanban"));
    expect(frame.pluginAddress("brainsty")).toBe(`${SHARED}/brainsty/index.html`);
  });

  it.each([true, false])(
    "changes for a plugin gone from the list asked anew, with a frame here: %s",
    async (framed) => {
      const { host, health, frame } = await on("windows");
      host.setOpen([community("kanban"), community("charts")]);
      if (framed) health.held("kanban", () => {});
      health.held("charts", () => {});
      ipc.open.mockResolvedValue([community("charts")]);

      await health.reopened();
      host.setOpen([community("kanban"), community("charts")]);

      expect(frame.pluginAddress("kanban")).toMatch(movedTo("kanban"));
      expect(frame.pluginAddress("charts")).toBe(`${alone("charts")}/charts/index.html`);
    },
  );
});

describe("two windows that move the same plugin out", () => {
  it("never land at the same place, however many each moved before", async () => {
    vi.setSystemTime(1_000_000);
    const main = await on("windows");
    main.health.stopAll("charts");
    main.health.stopAll("kanban");
    const hung = main.frame.pluginAddress("kanban");

    vi.setSystemTime(1_060_000);
    const block = await on("windows");
    const opened: string[] = [];
    for (let times = 0; times < 5; times += 1) {
      block.health.stopAll("kanban");
      opened.push(block.frame.pluginAddress("kanban"));
    }

    expect(hung).toMatch(movedTo("kanban"));
    expect(opened).not.toContain(hung);
  });
});

describe("a silence while Tisty's own share a process", () => {
  const listed = () => [community("kanban"), own("brainsty"), own("agents")];

  it("is not counted the first time, and parts all of Tisty's own, leaving the others as they were", async () => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());
    const before = host.openPlugins();

    await health.failed("brainsty", "silent");

    expect(ipc.failed).not.toHaveBeenCalled();
    expect(frame.pluginAddress("brainsty")).toBe(`${alone("brainsty")}/brainsty/index.html`);
    expect(frame.pluginAddress("agents")).toBe(`${alone("agents")}/agents/index.html`);
    expect(frame.pluginAddress("kanban")).toBe(`${alone("kanban")}/kanban/index.html`);
    const after = host.openPlugins();
    expect(after).toEqual(before);
    expect(after[0]).toBe(before[0]);
    expect(after[1]).not.toBe(before[1]);
    expect(after[2]).not.toBe(before[2]);
  });

  it("leaves the silences of Tisty's own uncounted for thirty seconds, then counts them", async () => {
    const { host, health } = await on("windows");
    host.setOpen(listed());
    await health.failed("brainsty", "silent");
    const parted = Date.now();

    vi.setSystemTime(parted + 29_000);
    const still = host.openPlugins();
    await health.failed("brainsty", "silent");
    await health.failed("agents", "silent");
    expect(ipc.failed).not.toHaveBeenCalled();
    expect(host.openPlugins()).toBe(still);

    vi.setSystemTime(parted + 30_100);
    await health.failed("agents", "silent");
    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("agents", "silent");
  });

  it("of a community plugin is counted at once and parts nobody", async () => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());

    await health.failed("kanban", "silent");

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("kanban", "silent");
    expect(frame.pluginAddress("brainsty")).toBe(`${SHARED}/brainsty/index.html`);
  });

  it("of a community plugin is counted within the thirty seconds too", async () => {
    const { host, health } = await on("windows");
    host.setOpen(listed());
    await health.failed("brainsty", "silent");

    await health.failed("kanban", "silent");

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("kanban", "silent");
  });

  it.each(["navigated", "unreadable"] as const)("is not what %s is: that counts", async (fault) => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());

    await health.failed("brainsty", fault);

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("brainsty", fault);
    expect(frame.pluginAddress("agents")).toBe(`${SHARED}/agents/index.html`);

    await health.failed("brainsty", "silent");
    await health.failed("agents", fault);
    expect(ipc.failed).toHaveBeenLastCalledWith("agents", fault);
    expect(ipc.failed).toHaveBeenCalledTimes(2);
  });

  it.each([
    ["mac", "tisty-plugin://localhost"],
    ["linux", SHARED],
  ] as const)("is counted as ever on %s, which has no places", async (system, origin) => {
    const { host, health, frame } = await on(system);
    host.setOpen(listed());
    const before = host.openPlugins();

    await health.failed("brainsty", "silent");

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("brainsty", "silent");
    expect(host.openPlugins()).toBe(before);
    for (const id of ["kanban", "brainsty", "agents"])
      expect(frame.pluginAddress(id)).toBe(`${origin}/${id}/index.html`);
  });
});

describe("when the process of a page ends", () => {
  const listed = () => [community("kanban"), own("brainsty"), own("agents")];

  it("opens all that shared it anew, each apart, and blames none", async () => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());
    const pages = [`${SHARED}/brainsty/index.html`, `${SHARED}/agents/card.html`];
    health.held("brainsty", () => {}, { address: pages[0], shared: true });
    health.held("agents", () => {}, { address: pages[1], shared: true });

    await health.fell(pages);

    expect(ipc.failed).not.toHaveBeenCalled();
    expect(frame.pluginAddress("brainsty")).toBe(`${alone("brainsty")}/brainsty/index.html`);
    expect(frame.pluginAddress("agents")).toBe(`${alone("agents")}/agents/index.html`);
  });

  it("tells it at once of one apart, even just after they parted, and once for all its pages", async () => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());
    const [stop, other] = [vi.fn(), vi.fn()];
    const pages = ["index.html", "card.html"].map((one) => `${alone("agents")}/agents/${one}`);
    health.held("agents", stop, { address: pages[0], shared: false });
    health.held("agents", other, { address: pages[1], shared: false });
    await health.failed("brainsty", "silent");
    ipc.failed.mockResolvedValue("restored");
    ipc.open.mockResolvedValue(listed());

    await health.fell(pages);

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("agents", "fallen");
    expect(stop).toHaveBeenCalledOnce();
    expect(other).toHaveBeenCalledOnce();
    expect(frame.pluginAddress("agents")).toMatch(movedTo("agents"));
  });

  it("asks a page inside a document only when the engine names none, or one of its own origin", async () => {
    const { host, health } = await on("windows");
    host.setOpen(listed());
    const call = vi.fn(async () => null);
    const bridge = { heard: true, stopped: false, usedAt: 0, call, stop: vi.fn() };
    const address = `${alone("kanban")}/kanban/block.html`;
    health.held("kanban", () => {}, { address, shared: false, nested: true, bridge });

    await health.fell([`${alone("agents")}/agents/index.html`]);
    expect(call).not.toHaveBeenCalled();

    await health.fell([`${alone("kanban")}/kanban/index.html`]);
    expect(call).toHaveBeenCalledTimes(1);

    await health.fell([]);
    expect(call).toHaveBeenCalledTimes(2);
    expect(ipc.failed).not.toHaveBeenCalled();
  });

  it("knows one that moved out, and says nothing of a page that ended in another window", async () => {
    const { host, health, frame } = await on("windows");
    host.setOpen(listed());
    health.stopAll("kanban");
    const moved = frame.pluginAddress("kanban");
    health.held("kanban", () => {}, { address: moved, shared: false });
    health.held("agents", () => {});

    await health.fell([
      `${alone("agents")}/agents/index.html`,
      `${SHARED}/brainsty/index.html`,
      "",
    ]);
    expect(ipc.failed).not.toHaveBeenCalled();
    expect(frame.pluginAddress("brainsty")).toBe(`${SHARED}/brainsty/index.html`);

    await health.fell([moved]);

    expect(ipc.failed).toHaveBeenCalledExactlyOnceWith("kanban", "fallen");
  });
});

const DOC = "doc-1";
const mounted = {
  plugin: "ideas",
  kind: "ideas",
  entry: "sheet.html",
  layout: "own",
  sheet: { doc: DOC, title: "Ideas", book: "", today: "2026-12-22", writable: true },
} as unknown as Mounted;

const page = () => {
  const port = ports[ports.length - 1];
  let asked = 0;
  const answers = new Map<number, (said: unknown) => void>();
  const send = (message: object) =>
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
  port.onmessage = ({ data }) => {
    const said = JSON.parse(data);
    if ("method" in said) return send({ id: said.id, result: null });
    answers.get(said.id)?.(said);
  };
  return (method: string, params: object) => {
    asked += 1;
    const id = asked;
    send({ id, method, params });
    return new Promise<unknown>((done) => answers.set(id, done));
  };
};

describe("when Tisty's own are parted", () => {
  const room = Element.prototype as unknown as { moveBefore?: (one: Node) => void };
  beforeEach(() => {
    room.moveBefore = function (this: Element, one: Node) {
      this.append(one);
    };
  });
  afterEach(() => {
    delete room.moveBefore;
  });

  it("moves an open sheet and still lands the write it had asked for", async () => {
    const { host, health, saving, PluginSheet } = await on("windows");
    const disk = { text: "one" };
    let land = () => {};
    ipc.call.mockImplementation(async (_id: string, name: string, args: { text: string }) => {
      if (name === "docs.get")
        return { id: DOC, print: "p1", body: { text: disk.text, cut: false } };
      await new Promise<void>((done) => (land = done));
      disk.text = args.text;
      return { id: DOC, print: "p2" };
    });
    host.setOpen([
      own("ideas", { granted: ["ui.sheets-others", "docs.read", "docs.write"] }),
      own("brainsty"),
    ]);
    render(<PluginSheet file="ideas.md" mounted={mounted} body="one" onFailed={() => {}} />);
    expect(srcs()).toEqual([`${SHARED}/ideas/sheet.html`]);
    const call = page();
    await act(async () => void (await call("docs.get", { id: DOC })));
    const answered = vi.fn();
    void call("docs.update", { id: DOC, print: "p1", text: "two" }).then(answered);
    await waitFor(() => expect(ipc.call.mock.calls.map((one) => one[1])).toContain("docs.update"));

    await act(() => health.failed("brainsty", "silent"));

    expect(srcs().sort()).toEqual(
      [`${SHARED}/ideas/sheet.html`, `${alone("ideas")}/ideas/sheet.html`].sort(),
    );
    expect(disk.text).toBe("one");
    expect(answered).not.toHaveBeenCalled();

    await act(async () => land());
    await waitFor(() => expect(srcs()).toEqual([`${alone("ideas")}/ideas/sheet.html`]));
    await act(() => saving.settled());

    expect(disk.text).toBe("two");
    expect(answered).toHaveBeenCalledWith(
      expect.objectContaining({ result: { id: DOC, print: "p2" } }),
    );
    expect(ipc.failed).not.toHaveBeenCalled();
  });

  it("moves an open card", async () => {
    const { host, health, PluginCard } = await on("windows");
    host.setOpen([
      own("ideas", {
        granted: ["ui.cards"],
        contributes: {
          ...nothing,
          cards: [{ id: "file", title: "Files", root: "agents", entry: "card.html" }],
        },
      }),
      own("brainsty"),
    ]);
    const card: MountedCard = { plugin: "ideas", card: "file", entry: "card.html", official: true };
    render(
      <PluginCard
        file="rule.md"
        mounted={card}
        locked={false}
        editing={false}
        rowsAbove={false}
        stands=""
        onBefore={async () => {}}
        onWritten={() => {}}
        places={[]}
        onMenu={() => {}}
        onFailed={() => {}}
      />,
    );
    expect(srcs()).toEqual([`${SHARED}/ideas/card.html`]);

    await act(() => health.failed("brainsty", "silent"));

    await waitFor(() => expect(srcs()).toEqual([`${alone("ideas")}/ideas/card.html`]));
  });

  it("draws a block anew at its own place, and leaves a community one as it stands", async () => {
    const { host, health, blocks } = await on("windows");
    const drawing = (language: string) => ({
      granted: ["ui.blocks"],
      contributes: { ...nothing, blocks: [{ language, title: language, entry: "block.html" }] },
    });
    host.setOpen([own("ideas", drawing("mine")), community("charts", drawing("theirs"))]);
    const doc = document.implementation.createHTMLDocument("x");
    doc.body.innerHTML = ["mine", "theirs"]
      .map(
        (one) => `<figure class="code"><pre><code class="language-${one}">a</code></pre></figure>`,
      )
      .join("");
    blocks.pluginBlocks(doc, host.openPlugins());
    const theirs = doc.querySelectorAll("iframe")[1];
    expect(srcs(doc)).toEqual([
      `${SHARED}/ideas/block.html`,
      `${alone("charts")}/charts/block.html`,
    ]);

    await health.failed("ideas", "silent");
    blocks.pluginBlocksAgain(doc, host.openPlugins());

    expect(srcs(doc)).toEqual([
      `${alone("ideas")}/ideas/block.html`,
      `${alone("charts")}/charts/block.html`,
    ]);
    expect(doc.querySelectorAll("iframe")[1]).toBe(theirs);
  });

  it("makes the hidden frames of Tisty's own anew, and keeps a community one", async () => {
    const { health, PluginHost } = await on("windows");
    const commanding = {
      granted: ["ui.commands"],
      contributes: { ...nothing, commands: [{ id: "go", title: "Go" }] },
    };
    const listed = [
      own("ideas", commanding),
      community("kanban", commanding),
      own("brainsty", commanding),
    ];
    const load = () => Promise.resolve(listed);
    render(<PluginHost load={load} />);
    await waitFor(() => expect(srcs()).toHaveLength(3), { timeout: 20_000 });
    expect(srcs()).toEqual([
      `${SHARED}/ideas/index.html`,
      `${alone("kanban")}/kanban/index.html`,
      `${SHARED}/brainsty/index.html`,
    ]);
    const kept = document.querySelectorAll("iframe")[1];

    await act(() => health.failed("brainsty", "silent"));

    await waitFor(() =>
      expect(srcs().sort()).toEqual(
        [
          `${alone("brainsty")}/brainsty/index.html`,
          `${alone("ideas")}/ideas/index.html`,
          `${alone("kanban")}/kanban/index.html`,
        ].sort(),
      ),
    );
    expect(document.contains(kept)).toBe(true);
  });
});

describe("whether a plugin is one of Tisty's own", () => {
  it.each([
    ["one Rust said runs with the others", own("kanban"), true],
    [
      "one with the provenance and no word of running with them",
      community("kanban", { provenance: "reviewedToChangeTisty" }),
      false,
    ],
    ["a loose one with an official's name", community("agents", { provenance: "loose" }), false],
    ["none", undefined, false],
  ])("is told by that word alone: %s", async (_which, plugin, ours) => {
    await on("windows");
    const { isTistys } = await import("../plugins/homes");

    expect(isTistys(plugin)).toBe(ours);
  });
});

describe("a page that sleeps while Tisty's own are parted", () => {
  const room = Element.prototype as unknown as { moveBefore?: (one: Node) => void };
  beforeEach(() => {
    vi.useFakeTimers({
      shouldAdvanceTime: true,
      toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "performance", "Date"],
    });
    room.moveBefore = function (this: Element, one: Node) {
      this.append(one);
    };
  });
  afterEach(() => {
    delete room.moveBefore;
  });

  const commanding = {
    granted: ["ui.commands"],
    contributes: { ...nothing, commands: [{ id: "go", title: "Go" }] },
  };
  const BRAIN = `${SHARED}/brainsty/index.html`;
  const APART = `${alone("brainsty")}/brainsty/index.html`;

  const hosting = async () => {
    const tisty = await on("windows");
    const list = [own("brainsty", commanding), own("ideas", { ...commanding, sleeps: true })];
    render(<tisty.PluginHost load={() => Promise.resolve(list)} />);
    await waitFor(() => expect(srcs()).toEqual([BRAIN]), { timeout: 20_000 });
    await act(() => vi.advanceTimersByTimeAsync(2_000));
    await act(async () => tisty.onDemand.wake("ideas"));
    await waitFor(() => expect(srcs()).toEqual([BRAIN, `${SHARED}/ideas/index.html`]));
    return tisty;
  };
  const asleep = async () => {
    const tisty = await hosting();
    await act(() => vi.advanceTimersByTimeAsync(tisty.onDemand.IDLE_MS));
    expect(srcs()).toEqual([BRAIN]);
    return tisty;
  };

  it("is not woken by it, and opens at its own place once it is asked for a command", async () => {
    const { health, host } = await asleep();

    await act(() => health.failed("brainsty", "silent"));
    await waitFor(() => expect(srcs()).toEqual([APART]));
    await act(() => vi.advanceTimersByTimeAsync(2_000));
    expect(srcs()).toEqual([APART]);

    let said: Promise<unknown> = Promise.resolve();
    act(() => {
      said = host.runCommand("ideas", { command: "go" });
    });
    await waitFor(() => expect(srcs()).toEqual([APART, `${alone("ideas")}/ideas/index.html`]));
    page();
    await act(async () => void (await said));
  });

  it("is made anew at its own place when it was awake", async () => {
    const { health } = await hosting();

    await act(() => health.failed("brainsty", "silent"));

    await waitFor(() =>
      expect(srcs().sort()).toEqual([APART, `${alone("ideas")}/ideas/index.html`].sort()),
    );
  });

  it("finds its entries as it left them when it opens at its own place", async () => {
    const { health, onDemand } = await asleep();
    const forgotten = () => ipc.forgot.mock.calls.filter((one) => String(one) === "ideas");
    expect(forgotten()).toHaveLength(1);

    await act(() => health.failed("brainsty", "silent"));
    await act(async () => onDemand.wake("ideas"));

    await waitFor(() => expect(srcs()).toContain(`${alone("ideas")}/ideas/index.html`));
    expect(forgotten()).toHaveLength(1);
  });

  it("starts anew, with nothing it had changed, when it was stopped while it slept", async () => {
    const { health, host } = await asleep();
    const forgotten = () => ipc.forgot.mock.calls.filter((one) => String(one) === "ideas");
    const listed = host.openPlugins();

    await act(async () => health.letGo("ideas"));
    await act(async () => host.setOpen(listed));
    expect(srcs()).toEqual([BRAIN]);
    let said: Promise<unknown> = Promise.resolve();
    act(() => {
      said = host.runCommand("ideas", { command: "go" });
    });
    await waitFor(() => expect(srcs()).toHaveLength(2));
    page();
    await act(async () => void (await said));

    expect(srcs()[1]).toMatch(movedTo("ideas"));
    expect(forgotten()).toHaveLength(2);
  });
});
