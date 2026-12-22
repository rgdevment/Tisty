import { act, cleanup, render, screen } from "@testing-library/react";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BlockShowing } from "../api/app";

const pluginBlock = vi.fn();
vi.mock("../api/plugins", () => ({
  pluginBlock: (asked: unknown) => pluginBlock(asked),
  pluginCall: vi.fn().mockResolvedValue({}),
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    close: vi.fn(),
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    startDragging: vi.fn(),
  }),
}));

type Wiring = {
  methods: Record<string, { permission: string; run(a: unknown): Promise<unknown> }>;
  grants: Map<string, unknown>;
};
const mounts: {
  plugin: { id: string; entry?: string };
  wiring: Wiring;
  call: ReturnType<typeof vi.fn>;
  stop: ReturnType<typeof vi.fn>;
}[] = [];

vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (into: HTMLElement, plugin: { id: string; entry?: string }, wiring: Wiring) => {
        const frame = into.ownerDocument.createElement("iframe");
        into.append(frame);
        const call = vi.fn().mockResolvedValue(null);
        const stop = vi.fn();
        mounts.push({ plugin, wiring, call, stop });
        return { frame, bridge: { call, stop, stopped: false }, stop };
      },
    ),
  };
});

import BlockWindow, { linesBetween } from "../plugins/BlockWindow";
import { pluginBlocks } from "../plugins/blocks";
import { BridgeRefusal } from "../plugins/bridge";

const plugin = (granted: string[], window?: string): OpenPlugin => ({
  id: "charts",
  name: "Charts",
  granted,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [
      { language: "chart", title: "Chart", entry: "block.html", ...(window ? { window } : {}) },
    ],
  },
});

const FENCE = (at: string, lang = "chart", src = "x") =>
  `<figure class="code" data-at="${at}"><pre><code class="language-${lang}">${src}</code></pre></figure>`;
const pageDoc = (html: string) => {
  const doc = document.implementation.createHTMLDocument("x");
  doc.body.innerHTML = html;
  return doc;
};

beforeEach(() => {
  mounts.length = 0;
  pluginBlock.mockReset().mockResolvedValue(undefined);
});
afterEach(() => cleanup());

describe("linesBetween", () => {
  it("marks equal text as same only", () => {
    expect(linesBetween("a\nb", "a\nb")).toEqual([
      { side: "same", text: "a" },
      { side: "same", text: "b" },
    ]);
  });
  it("takes out and puts in a changed line, keeping the rest in order", () => {
    expect(linesBetween("a\nb\nc", "a\nB\nc")).toEqual([
      { side: "same", text: "a" },
      { side: "tisty", text: "b" },
      { side: "file", text: "B" },
      { side: "same", text: "c" },
    ]);
  });
  it("shows an appended and a removed line", () => {
    expect(linesBetween("a", "a\nb")).toEqual([
      { side: "same", text: "a" },
      { side: "file", text: "b" },
    ]);
    expect(linesBetween("a\nb", "a")).toEqual([
      { side: "same", text: "a" },
      { side: "tisty", text: "b" },
    ]);
  });
  it("compares what would be written, so a last line break or a carriage return is no change", () => {
    expect(linesBetween("a\n", "a")).toEqual([{ side: "same", text: "a" }]);
    expect(linesBetween("a\nb\n", "a\r\nb")).toEqual([
      { side: "same", text: "a" },
      { side: "same", text: "b" },
    ]);
  });
  it("handles empty text and fully different text", () => {
    expect(linesBetween("", "")).toEqual([{ side: "same", text: "" }]);
    const all = linesBetween("a\nb", "c\nd");
    expect(all.filter((l) => l.side === "same")).toHaveLength(0);
    expect(all.filter((l) => l.side === "tisty").map((l) => l.text)).toEqual(["a", "b"]);
    expect(all.filter((l) => l.side === "file").map((l) => l.text)).toEqual(["c", "d"]);
  });
  it("falls back to all old then all new when the table would be too big", () => {
    const a = Array.from({ length: 1001 }, (_, n) => `a${n}`).join("\n");
    const b = Array.from({ length: 1001 }, (_, n) => `a${n}`).join("\n");
    const got = linesBetween(a, b);
    expect(got).toHaveLength(2002);
    expect(got.slice(0, 1001).every((l) => l.side === "tisty")).toBe(true);
    expect(got.slice(1001).every((l) => l.side === "file")).toBe(true);
  });
  it("keeps the longest common run, not just the first match", () => {
    const got = linesBetween("a\nb\nc\nd", "b\nc\nx");
    expect(got.filter((l) => l.side === "same").map((l) => l.text)).toEqual(["b", "c"]);
  });
});

describe("block.open", () => {
  it("is absent without a window or without an opener", () => {
    pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"])], vi.fn());
    expect(mounts[0].wiring.methods["block.open"]).toBeUndefined();
    pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"], "window.html")]);
    expect(mounts[1].wiring.methods["block.open"]).toBeUndefined();
  });

  it("calls the opener with the plugin, language, byte start and nth among its own language", async () => {
    const onOpen = vi.fn();
    const doc = pageDoc(
      FENCE("3-20") +
        FENCE("30-40", "other") +
        FENCE("50-60", "chart", "b") +
        FENCE("70-80", "chart", "c"),
    );
    pluginBlocks(doc, [plugin(["ui.blocks"], "window.html")], onOpen);
    const open = mounts[1].wiring.methods["block.open"];
    expect(open.permission).toBe("ui.blocks");
    await open.run(undefined);
    expect(onOpen).toHaveBeenCalledWith("charts", "chart", 50, 1, "b");
    await mounts[0].wiring.methods["block.open"].run(undefined);
    expect(onOpen).toHaveBeenLastCalledWith("charts", "chart", 3, 0, "x");
    await mounts[2].wiring.methods["block.open"].run(undefined);
    expect(onOpen).toHaveBeenLastCalledWith("charts", "chart", 70, 2, "c");
  });

  it("is refused without a click or a key of the person", async () => {
    const onOpen = vi.fn();
    pluginBlocks(pageDoc(FENCE("1-2")), [plugin(["ui.blocks"], "w.html")], onOpen);
    const open = mounts[0].wiring.methods["block.open"];
    const active = vi.fn(() => false);
    Object.defineProperty(navigator, "userActivation", {
      configurable: true,
      value: {
        get isActive() {
          return active();
        },
      },
    });
    try {
      await expect(open.run(undefined)).rejects.toMatchObject({ code: "denied" });
      expect(onOpen).not.toHaveBeenCalled();
      active.mockReturnValue(true);
      await open.run(undefined);
      expect(onOpen).toHaveBeenCalledTimes(1);
    } finally {
      Reflect.deleteProperty(navigator, "userActivation");
    }
  });

  it("is refused once the block is dropped", async () => {
    const onOpen = vi.fn();
    const lent = pluginBlocks(pageDoc(FENCE("1-2")), [plugin(["ui.blocks"], "w.html")], onOpen);
    const open = mounts[0].wiring.methods["block.open"];
    lent[0].drop();
    await expect(open.run(undefined)).rejects.toBeInstanceOf(BridgeRefusal);
    expect(onOpen).not.toHaveBeenCalled();
  });
});

describe("BlockWindow", () => {
  const shown = (granted = ["ui.blocks", "blocks.write"]): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source: "one\ntwo",
    language: "chart",
    window: "window.html",
    plugin: plugin(granted, "window.html"),
  });
  const methods = () => mounts[0].wiring.methods;

  it("lets the page in the window call linked.check under the linked permission held", async () => {
    render(<BlockWindow shown={shown(["ui.blocks", "linked.write"])} />);
    await act(async () => undefined);

    expect(mounts[0].wiring.methods["linked.check"]?.permission).toBe("linked.write");
    expect(mounts[0].wiring.grants.has("linked.write")).toBe(true);
  });

  it("mounts the plugin at its window page with its grants", () => {
    render(<BlockWindow shown={shown()} />);
    expect(mounts[0].plugin).toEqual({
      id: "charts",
      page: "block-window",
      entry: "window.html",
    });
    expect([...mounts[0].wiring.grants.keys()]).toEqual(["ui.blocks", "blocks.write"]);
  });

  it("block.read answers the language and current source", async () => {
    render(<BlockWindow shown={shown()} />);
    expect(methods()["block.read"].permission).toBe("ui.blocks");
    expect(await methods()["block.read"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
    });
  });

  it("block.write needs blocks.write, writes through Rust and updates what block.read says", async () => {
    render(<BlockWindow shown={shown()} />);
    const write = methods()["block.write"];
    expect(write.permission).toBe("blocks.write");
    await write.run({ source: "new" });
    expect(pluginBlock).toHaveBeenCalledWith({ kind: "write", now: "new" });
    expect(await methods()["block.read"].run(undefined)).toEqual({
      language: "chart",
      source: "new",
    });
  });

  it("block.write refuses bad arguments without calling Rust", async () => {
    render(<BlockWindow shown={shown()} />);
    const write = methods()["block.write"];
    await expect(write.run({ source: 3 })).rejects.toBeInstanceOf(BridgeRefusal);
    await expect(write.run(null)).rejects.toBeInstanceOf(BridgeRefusal);
    await expect(write.run({ source: "a".repeat(200_001) })).rejects.toBeInstanceOf(BridgeRefusal);
    expect(pluginBlock).not.toHaveBeenCalled();
  });

  it("block.write refused when Rust fails, keeping the old source and showing a notice", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    render(<BlockWindow shown={shown()} />);
    await expect(methods()["block.write"].run({ source: "new" })).rejects.toBeInstanceOf(
      BridgeRefusal,
    );
    expect(await methods()["block.read"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
    });
    expect(await screen.findByRole("alert")).toBeTruthy();
  });

  it("block.propose answers at once, shows the dialog inside .tisty-own with the diff, and does not write", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    const propose = methods()["block.propose"];
    expect(propose.permission).toBe("ui.blocks");
    let answer: unknown = "unset";
    await act(async () => {
      answer = await propose.run({ source: "one\nthree" });
    });
    expect(answer).toBeNull();
    const own = container.querySelector(".tisty-own");
    expect(own).not.toBeNull();
    expect(own?.querySelector("[role=dialog], dialog")).not.toBeNull();
    expect(own?.textContent).toContain("three");
    expect(own?.textContent).toContain("two");
    expect(pluginBlock).not.toHaveBeenCalled();
  });

  it("a second propose while one waits is refused as busy", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "a" });
    });
    await expect(methods()["block.propose"].run({ source: "b" })).rejects.toMatchObject({
      message: expect.stringContaining("busy"),
    });
  });

  const last = <T,>(list: T[]): T => list[list.length - 1];
  const buttons = (container: HTMLElement) =>
    Array.from(container.querySelectorAll(".tisty-own button")) as HTMLButtonElement[];

  it("accepting writes through accept and tells the plugin accepted", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "one\nthree" });
    });
    const accept = last(buttons(container));
    await act(async () => accept.click());
    expect(pluginBlock).toHaveBeenCalledWith({ kind: "accept", now: "one\nthree" });
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      accepted: true,
      source: "one\nthree",
    });
    expect(container.querySelector(".tisty-own")).toBeNull();
    // Free again for the next proposal.
    await act(async () => {
      await methods()["block.propose"].run({ source: "z" });
    });
  });

  it("refusing tells the plugin accepted:false with the unchanged source, and writes nothing", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "one\nthree" });
    });
    const refuse =
      buttons(container).find((b) => b.textContent === "Leave it as it is") ??
      buttons(container)[buttons(container).length - 2];
    await act(async () => refuse?.click());
    expect(pluginBlock).not.toHaveBeenCalled();
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      accepted: false,
      source: "one\ntwo",
    });
    expect(container.querySelector(".tisty-own")).toBeNull();
  });

  it("an accept that Rust refuses tells the plugin accepted:false, keeps the source and shows a note", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "q" });
    });
    await act(async () => last(buttons(container)).click());
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      accepted: false,
      source: "one\ntwo",
    });
    expect(await methods()["block.read"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
    });
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(container.querySelector(".tisty-own")).toBeNull();
  });

  it("while an accept is in flight both buttons are disabled and a second decision is ignored", async () => {
    let finish: () => void = () => {};
    pluginBlock.mockReturnValueOnce(new Promise<void>((resolve) => (finish = resolve)));
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "q" });
    });
    const [refuse, accept] = buttons(container);
    await act(async () => accept.click());
    expect(refuse.disabled).toBe(true);
    expect(accept.disabled).toBe(true);
    await act(async () => {
      refuse.click();
      accept.click();
    });
    expect(pluginBlock).toHaveBeenCalledTimes(1);
    expect(mounts[0].call).not.toHaveBeenCalled();
    await act(async () => finish());
    expect(mounts[0].call).toHaveBeenCalledTimes(1);
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", { accepted: true, source: "q" });
  });

  it("one write at a time: a write or a proposal asked meanwhile is refused as busy", async () => {
    let finish: () => void = () => {};
    pluginBlock.mockReturnValueOnce(new Promise<void>((resolve) => (finish = resolve)));
    const { container } = render(<BlockWindow shown={shown()} />);
    const first = methods()["block.write"].run({ source: "a" });
    await expect(methods()["block.write"].run({ source: "b" })).rejects.toMatchObject({
      code: "busy",
    });
    await expect(methods()["block.propose"].run({ source: "b" })).rejects.toMatchObject({
      code: "busy",
    });
    expect(container.querySelector(".tisty-own")).toBeNull();
    await act(async () => {
      finish();
      await first;
    });
    await act(async () => {
      await methods()["block.write"].run({ source: "b" });
    });
    expect(pluginBlock).toHaveBeenLastCalledWith({ kind: "write", now: "b" });
  });

  it("a write is refused while the person reads a proposal", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "a" });
    });
    await expect(methods()["block.write"].run({ source: "b" })).rejects.toMatchObject({
      code: "busy",
    });
    expect(pluginBlock).not.toHaveBeenCalled();
  });

  it("can write again after one Rust refused", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()
        ["block.write"].run({ source: "a" })
        .catch(() => {});
    });
    await act(async () => {
      await methods()["block.write"].run({ source: "b" });
    });
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says the plugin and its block in the language Tisty speaks", () => {
    const one = shown();
    render(
      <BlockWindow
        shown={{
          ...one,
          plugin: {
            ...one.plugin,
            locales: { en: { name: "Spoken charts", blocks: { chart: "Spoken chart" } } },
          },
        }}
      />,
    );
    expect(screen.getByText("Spoken chart")).toBeTruthy();
    expect(screen.getByText("Spoken charts · Doc")).toBeTruthy();
  });

  it("stops the frame when the window goes", () => {
    const { unmount } = render(<BlockWindow shown={shown()} />);
    unmount();
    expect(mounts[0].stop).toHaveBeenCalled();
  });
});

describe("BlockWindow says what is not saved", () => {
  const shown = (): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source: "one",
    language: "chart",
    window: "window.html",
    plugin: plugin(["ui.blocks"], "window.html"),
  });
  const hold = () => mounts[0].wiring.methods["block.hold"];
  const stopped = () =>
    (mounts[0].wiring as unknown as { onStopped: (fault?: unknown) => void }).onStopped;
  const told = () => pluginBlock.mock.calls.map(([asked]) => asked);

  it("is a method of ui.blocks, and nothing is told while nothing is held", async () => {
    render(<BlockWindow shown={shown()} />);
    expect(hold().permission).toBe("ui.blocks");
    await act(async () => {
      await hold().run({ source: null });
    });
    expect(pluginBlock).not.toHaveBeenCalled();
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });

  it("tells Rust and says so in the title bar, and takes it back when it is saved", async () => {
    render(<BlockWindow shown={shown()} />);
    let answer: unknown = "unset";
    await act(async () => {
      answer = await hold().run({ source: "words" });
    });
    expect(answer).toBeNull();
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);
    expect(screen.getByText("Not saved yet")).toBeTruthy();

    await act(async () => {
      await hold().run({ source: null });
    });
    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: false },
    ]);
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });

  it("holds an empty text too, and only null lets go", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await hold().run({ source: "" });
    });
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);
    expect(screen.getByText("Not saved yet")).toBeTruthy();

    await act(async () => {
      await hold().run({ source: null });
    });
    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: false },
    ]);
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });

  it("holds a text as long as the longest a block takes", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await hold().run({ source: "a".repeat(200_000) });
    });
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);
  });

  it("refuses a missing source, another type or a too long text as invalid, telling nothing", async () => {
    render(<BlockWindow shown={shown()} />);
    for (const args of [
      null,
      undefined,
      {},
      { unsaved: true },
      { source: undefined },
      { source: true },
      { source: false },
      { source: 1 },
      { source: ["words"] },
      { source: {} },
      { source: "a".repeat(200_001) },
      true,
      "words",
    ])
      await expect(hold().run(args)).rejects.toMatchObject({ code: "invalid" });
    expect(pluginBlock).not.toHaveBeenCalled();
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });

  it("tells Rust only when it changes", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await hold().run({ source: "words" });
      await hold().run({ source: "words" });
      await hold().run({ source: null });
      await hold().run({ source: null });
    });
    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: false },
    ]);
  });

  it("tells one after another, so an older word never lands after a newer one", async () => {
    const gates: (() => void)[] = [];
    pluginBlock.mockImplementation(() => new Promise<void>((open) => gates.push(() => open())));
    render(<BlockWindow shown={shown()} />);
    let both: Promise<unknown[]> = Promise.resolve([]);
    await act(async () => {
      both = Promise.all([hold().run({ source: "words" }), hold().run({ source: null })]);
      await Promise.resolve();
    });
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);
    await act(async () => {
      gates[0]();
      await vi.waitFor(() => expect(gates).toHaveLength(2));
    });
    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: false },
    ]);
    await act(async () => {
      gates[1]();
      await both;
    });
  });

  it("can tell again what a failed telling did not carry, and the next ones still go", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await expect(hold().run({ source: "words" })).rejects.toThrow("moved");
    });
    await act(async () => {
      await hold().run({ source: "words" });
    });
    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: true },
    ]);
  });

  it("holds nothing once the plugin stops: Rust is told it is saved, and the title bar says nothing", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await hold().run({ source: "words" });
    });
    await act(async () => {
      stopped()("silent");
      await vi.waitFor(() => expect(pluginBlock).toHaveBeenCalledTimes(2));
    });
    expect(told()[told().length - 1]).toEqual({ kind: "unsaved", unsaved: false });
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });

  it("tells nothing when a plugin that held nothing stops, and a failed telling is let be", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      stopped()();
    });
    expect(pluginBlock).not.toHaveBeenCalled();
    await act(async () => {
      await hold().run({ source: "words" });
    });
    pluginBlock.mockRejectedValue(new Error("gone"));
    await act(async () => {
      stopped()("silent");
      await Promise.resolve();
    });
    expect(screen.queryByText("Not saved yet")).toBeNull();
  });
});
