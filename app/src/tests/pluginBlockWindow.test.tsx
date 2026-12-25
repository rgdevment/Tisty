import { readFileSync } from "node:fs";
import { act, cleanup, render, renderHook, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BlockShowing } from "../api/app";
import { t } from "../locales";
import { NUMBERS } from "../plugins/api";
import BlockWindow, { linesBetween } from "../plugins/BlockWindow";
import { pluginBlocks } from "../plugins/blocks";
import { type Bridge, BridgeRefusal, CALL_TIMEOUT_MS } from "../plugins/bridge";
import { held } from "../plugins/health";
import { letUnlandedGo, useUnlanded } from "../plugins/unlanded";
import {
  framing,
  mounts,
  plugin,
  pluginBlock,
  pluginBlockOrder,
  pluginCopy,
  pluginSave,
  reset,
  tells,
} from "./blockWindowStubs";

vi.mock("../api/plugins", async () => (await import("./blockWindowStubs")).apiPlugins);
vi.mock("../api/events", async (original) =>
  (await import("./blockWindowStubs")).apiEvents(await original()),
);
vi.mock("@tauri-apps/api/window", async () => (await import("./blockWindowStubs")).tauriWindow);
vi.mock("../plugins/frame", async (original) =>
  (await import("./blockWindowStubs")).pluginFrame(await original()),
);

const writeText = vi.hoisted(() => vi.fn<(text: string) => Promise<void>>());
vi.mock("@tauri-apps/plugin-clipboard-manager", async (original) => ({
  ...(await original<object>()),
  writeText,
}));

beforeEach(() => {
  reset();
  writeText.mockReset().mockResolvedValue(undefined);
  letUnlandedGo("charts");
});
afterEach(() => cleanup());

const FENCE = (at: string, lang = "chart", src = "x") =>
  `<figure class="code" data-at="${at}"><pre><code class="language-${lang}">${src}</code></pre></figure>`;
const pageDoc = (html: string) => {
  const doc = document.implementation.createHTMLDocument("x");
  doc.body.innerHTML = html;
  return doc;
};

const accepting = (container: HTMLElement) => {
  const own = Array.from(container.querySelectorAll(".tisty-own button")) as HTMLButtonElement[];
  return own[own.length - 1];
};
const accepted = async (container: HTMLElement) => {
  await vi.waitFor(() => expect(accepting(container).disabled).toBe(false));
  await act(async () => accepting(container).click());
};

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
  it("is missing without a window or without an opener", async () => {
    pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"])], { open: vi.fn() });
    pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"], "window.html")], {});
    for (const one of mounts)
      await expect(one.wiring.methods["block.open"].run(undefined)).rejects.toMatchObject({
        code: "missing",
      });
  });

  it("calls the opener with the plugin, language, byte start and nth among its own language", async () => {
    const onOpen = vi.fn();
    const doc = pageDoc(
      FENCE("3-20") +
        FENCE("30-40", "other") +
        FENCE("50-60", "chart", "b") +
        FENCE("70-80", "chart", "c"),
    );
    pluginBlocks(doc, [plugin(["ui.blocks"], "window.html")], { open: onOpen });
    const open = mounts[1].wiring.methods["block.open"];
    expect(open.permission).toBe("ui.blocks");
    mounts[1].wiring.onActed?.();
    await open.run(undefined);
    expect(onOpen).toHaveBeenCalledWith("charts", "chart", 50, 1, "b");
    mounts[0].wiring.onActed?.();
    await mounts[0].wiring.methods["block.open"].run(undefined);
    expect(onOpen).toHaveBeenLastCalledWith("charts", "chart", 3, 0, "x");
    mounts[2].wiring.onActed?.();
    await mounts[2].wiring.methods["block.open"].run(undefined);
    expect(onOpen).toHaveBeenLastCalledWith("charts", "chart", 70, 2, "c");
  });

  it("is refused without a click or a key of the person", async () => {
    const onOpen = vi.fn();
    pluginBlocks(pageDoc(FENCE("1-2")), [plugin(["ui.blocks"], "w.html")], { open: onOpen });
    const open = mounts[0].wiring.methods["block.open"];
    await expect(open.run(undefined)).rejects.toMatchObject({ code: "denied" });
    expect(onOpen).not.toHaveBeenCalled();

    mounts[0].wiring.onActed?.();
    await open.run(undefined);
    await expect(open.run(undefined)).rejects.toMatchObject({ code: "denied" });
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("is refused once the block is dropped", async () => {
    const onOpen = vi.fn();
    const lent = pluginBlocks(pageDoc(FENCE("1-2")), [plugin(["ui.blocks"], "w.html")], {
      open: onOpen,
    });
    const open = mounts[0].wiring.methods["block.open"];
    lent[0].drop();
    await expect(open.run(undefined)).rejects.toMatchObject({ code: "stopped" });
    expect(onOpen).not.toHaveBeenCalled();
  });
});

describe("BlockWindow", () => {
  const shown = (granted = ["ui.blocks", "blocks.write"], asks = false): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source: "one\ntwo",
    language: "chart",
    window: "window.html",
    plugin: plugin(granted, "window.html"),
    asks,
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
      from: expect.objectContaining({ id: "charts" }),
    });
    expect([...mounts[0].wiring.grants.keys()]).toEqual(["ui.blocks", "blocks.write"]);
  });

  it("names the plugin's frame after the block, with no title to hover over", () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    const frame = container.querySelector("iframe") as HTMLIFrameElement;
    expect(frame.getAttribute("aria-label")).toBe("Chart");
    expect(frame.hasAttribute("title")).toBe(false);
  });

  it("block.get answers the language and current source", async () => {
    render(<BlockWindow shown={shown()} />);
    expect(methods()["block.get"].permission).toBe("ui.blocks");
    expect(await methods()["block.get"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
      asks: false,
    });
  });

  it("block.update needs blocks.write, writes through Rust and updates what block.get says", async () => {
    render(<BlockWindow shown={shown()} />);
    const write = methods()["block.update"];
    expect(write.permission).toBe("blocks.write");
    await write.run({ source: "new" });
    expect(pluginBlock).toHaveBeenCalledWith({ kind: "write", now: "new", over: "one\ntwo" });
    expect(await methods()["block.get"].run(undefined)).toEqual({
      language: "chart",
      source: "new",
      asks: false,
    });
  });

  it("block.update refuses bad arguments without calling Rust", async () => {
    render(<BlockWindow shown={shown()} />);
    const write = methods()["block.update"];
    await expect(write.run({ source: 3 })).rejects.toBeInstanceOf(BridgeRefusal);
    await expect(write.run(null)).rejects.toBeInstanceOf(BridgeRefusal);
    await expect(write.run({ source: "a".repeat(200_001) })).rejects.toBeInstanceOf(BridgeRefusal);
    expect(pluginBlock).not.toHaveBeenCalled();
  });

  it("block.update refused when Rust fails, keeping the old source and showing a notice", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    render(<BlockWindow shown={shown()} />);
    await expect(methods()["block.update"].run({ source: "new" })).rejects.toBeInstanceOf(
      BridgeRefusal,
    );
    expect(await methods()["block.get"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
      asks: false,
    });
    expect(await screen.findByRole("alert")).toBeTruthy();
  });

  it("a write that another program holds up is said with no promise to try again", async () => {
    pluginBlock.mockRejectedValueOnce({ code: "documentHeldOpen" });
    render(<BlockWindow shown={shown()} />);
    await expect(methods()["block.update"].run({ source: "new" })).rejects.toBeInstanceOf(
      BridgeRefusal,
    );
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginSaidHeld"));
  });

  it("an accept that another program holds up is said with no promise to try again", async () => {
    pluginBlock.mockRejectedValueOnce({ code: "documentHeldOpen" });
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "q" });
    });
    await accepted(container);
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginSaidHeld"));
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

  const buttons = (container: HTMLElement) =>
    Array.from(container.querySelectorAll(".tisty-own button")) as HTMLButtonElement[];

  it("accepting writes through accept and tells the plugin accepted", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "one\nthree" });
    });
    await accepted(container);
    expect(pluginBlock).toHaveBeenCalledWith({
      kind: "accept",
      now: "one\nthree",
      over: "one\ntwo",
    });
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      answer: "done",
      source: "one\nthree",
    });
    expect(container.querySelector(".tisty-own")).toBeNull();
    // Free again for the next proposal.
    await act(async () => {
      await methods()["block.propose"].run({ source: "z" });
    });
  });

  it("refusing tells the plugin declined with the unchanged source, and writes nothing", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "one\nthree" });
    });
    const refuse = buttons(container).find((b) => b.textContent === t("pluginBlockRefuse"));
    await act(async () => refuse?.click());
    expect(pluginBlock).not.toHaveBeenCalled();
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      answer: "declined",
      source: "one\ntwo",
    });
    expect(container.querySelector(".tisty-own")).toBeNull();
  });

  it("an accept that Rust refuses tells the plugin it failed, keeps the source and shows a note", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "q" });
    });
    await accepted(container);
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      answer: "failed",
      source: "one\ntwo",
    });
    expect(await methods()["block.get"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
      asks: false,
    });
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(container.querySelector(".tisty-own")).toBeNull();
  });

  it("while an accept is in flight both buttons are disabled and a second decision is ignored", async () => {
    let finish: () => void = () => {};
    pluginBlock.mockReturnValueOnce(new Promise<null>((resolve) => (finish = () => resolve(null))));
    const { container } = render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "q" });
    });
    const [refuse, accept] = buttons(container);
    await accepted(container);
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
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", { answer: "done", source: "q" });
  });

  it("cuts by the clock every call the contract gives a time limit, and no other", () => {
    const contract: { methods: { name: string; "x-tisty-limits": object }[] } = JSON.parse(
      readFileSync("../packages/tisty-api/contract/openrpc.json", "utf8"),
    );
    render(<BlockWindow shown={shown()} />);
    const here = contract.methods.filter(({ name }) => name in methods());
    const endless = here.filter((one) => !("timeoutMs" in one["x-tisty-limits"]));
    const uncut = here.filter(({ name }) => methods()[name].lasting || methods()[name].patient);
    expect(uncut.map((one) => one.name)).toContain("block.update");
    expect(uncut).toEqual(endless);
  });

  it("one write at a time: a write or a proposal asked meanwhile is refused as busy", async () => {
    let finish: () => void = () => {};
    pluginBlock.mockReturnValueOnce(new Promise<null>((resolve) => (finish = () => resolve(null))));
    const { container } = render(<BlockWindow shown={shown()} />);
    const first = methods()["block.update"].run({ source: "a" });
    await expect(methods()["block.update"].run({ source: "b" })).rejects.toMatchObject({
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
      await methods()["block.update"].run({ source: "b" });
    });
    expect(pluginBlock).toHaveBeenLastCalledWith({ kind: "write", now: "b", over: "a" });
  });

  it("a write is refused while the person reads a proposal", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.propose"].run({ source: "a" });
    });
    await expect(methods()["block.update"].run({ source: "b" })).rejects.toMatchObject({
      code: "busy",
    });
    expect(pluginBlock).not.toHaveBeenCalled();
  });

  it.each([
    { why: "names nothing", problem: { code: "blockDenied" }, said: "blockDenied" },
    {
      why: "names a computer",
      problem: { code: "writesBehind", name: "Laptop" },
      said: "pluginSaidFailed",
    },
    {
      why: "names a file",
      problem: new Error("C:\\Users\\Ann\\Laptop.md"),
      said: "pluginSaidFailed",
    },
  ] as const)(
    "tells the plugin a failed write in a sentence, when Rust's reason $why",
    async ({ problem, said }) => {
      pluginBlock.mockRejectedValueOnce(problem);
      framing.overAPort = true;
      render(<BlockWindow shown={shown()} />);
      const port = mounts[0].page as MessagePort;
      const heard = new Promise<string>((done) => {
        port.onmessage = ({ data }) => done(data);
      });

      port.postMessage(
        JSON.stringify({
          jsonrpc: "2.0",
          id: 1,
          method: "block.update",
          params: { source: "new" },
        }),
      );
      let answer = "";
      await act(async () => {
        answer = await heard;
      });
      port.close();

      expect(JSON.parse(answer).error).toEqual({
        code: NUMBERS.failed,
        message: "failed",
        data: { said: t(said) },
      });
      expect(answer).not.toMatch(/Laptop|Ann/);
    },
  );

  describe("a write that takes longer than any other call may", () => {
    afterEach(() => vi.useRealTimers());

    const slowly = async () => {
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      let land = (_: string | null) => {};
      let fail = (_: unknown) => {};
      pluginBlock.mockReturnValueOnce(
        new Promise<string | null>((done, refuse) => {
          land = done;
          fail = refuse;
        }),
      );
      framing.overAPort = true;
      render(<BlockWindow shown={shown()} />);
      const port = mounts[0].page as MessagePort;
      const answers: { id: number; result?: unknown; error?: { message: string } }[] = [];
      port.onmessage = ({ data }) => answers.push(JSON.parse(data));
      const ask = (id: number, method: string, params: object) =>
        port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
      ask(1, "block.update", { source: "new" });
      await vi.waitFor(() => expect(pluginBlock).toHaveBeenCalledTimes(1));
      await act(async () => vi.advanceTimersByTime(6 * CALL_TIMEOUT_MS));
      // Whatever had been said before this answer would have come before it.
      ask(2, "block.get", {});
      await vi.waitFor(() => expect(answers.map((one) => one.id)).toContain(2));
      expect(answers.map((one) => one.id)).toEqual([2]);
      const answered = async () => {
        await vi.waitFor(() => expect(answers).toHaveLength(2));
        port.close();
        return answers[1];
      };
      return { land, fail, answered };
    };

    it("is told as written once it is", async () => {
      const { land, answered } = await slowly();

      await act(async () => land(null));

      expect(await answered()).toMatchObject({ id: 1, result: null });
      expect(screen.queryByRole("alert")).toBeNull();
    });

    it("is told as failed only once it has failed, and said in the window", async () => {
      const { fail, answered } = await slowly();
      expect(screen.queryByRole("alert")).toBeNull();

      await act(async () => fail({ code: "documentHeldOpen" }));

      expect((await answered()).error?.message).toBe("failed");
      expect(screen.getByRole("alert").textContent).toBe(t("pluginSaidHeld"));
    });

    it("is told as changed when the block said something else by then", async () => {
      const { land, answered } = await slowly();

      await act(async () => land("theirs"));

      expect((await answered()).error?.message).toBe("changed");
    });
  });

  it("can write again after one Rust refused", async () => {
    pluginBlock.mockRejectedValueOnce(new Error("moved"));
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()
        ["block.update"].run({ source: "a" })
        .catch(() => {});
    });
    await act(async () => {
      await methods()["block.update"].run({ source: "b" });
    });
    expect(screen.queryByRole("alert")).toBeNull();
  });

  describe("when the fence changed under the window", () => {
    const write = (args: unknown) => methods()["block.update"].run(args);
    const read = () => methods()["block.get"].run(undefined);
    const overs = () => pluginBlock.mock.calls.map(([asked]) => asked.over);

    it("writes over the words the window opened with, then over the last written", async () => {
      render(<BlockWindow shown={shown()} />);

      await write({ source: "a" });
      await write({ source: "b" });

      expect(pluginBlock.mock.calls.map(([asked]) => asked)).toStrictEqual([
        { kind: "write", now: "a", over: "one\ntwo" },
        { kind: "write", now: "b", over: "a" },
      ]);
      expect(await read()).toEqual({ language: "chart", source: "b", asks: false });
    });

    it("takes no `over` from the plugin, whatever it holds, without calling Rust", async () => {
      render(<BlockWindow shown={shown()} />);

      for (const over of ["theirs", "", 3, null, {}, ["x"]])
        await expect(write({ source: "a", over })).rejects.toMatchObject({ code: "invalid" });

      expect(pluginBlock).not.toHaveBeenCalled();
    });

    it("goes on writing over the old words after changed until block.get is asked", async () => {
      pluginBlock.mockResolvedValueOnce("fresh").mockResolvedValueOnce("fresh");
      render(<BlockWindow shown={shown()} />);
      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      expect(overs()).toEqual(["one\ntwo", "one\ntwo"]);
    });

    it("writes over what changed once block.get told the plugin", async () => {
      pluginBlock.mockResolvedValueOnce("fresh");
      render(<BlockWindow shown={shown()} />);
      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      await read();
      await write({ source: "mine" });

      expect(overs()).toEqual(["one\ntwo", "fresh"]);
    });

    it("is refused as changed, and block.get then says the words of the fence now", async () => {
      pluginBlock.mockResolvedValueOnce("fresh\nwords");
      render(<BlockWindow shown={shown()} />);

      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      expect(await read()).toEqual({ language: "chart", source: "fresh\nwords", asks: false });
      expect(screen.queryByRole("alert")).toBeNull();
    });

    it("is refused as changed also for an empty fence, as it is no failure", async () => {
      pluginBlock.mockResolvedValueOnce("");
      render(<BlockWindow shown={shown()} />);

      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      expect(await read()).toEqual({ language: "chart", source: "", asks: false });
    });

    it("is not busy for the next write after a refusal as changed", async () => {
      pluginBlock.mockResolvedValueOnce("fresh");
      render(<BlockWindow shown={shown()} />);
      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      await read();
      await write({ source: "mine" });

      expect(pluginBlock.mock.calls.map(([asked]) => asked)).toEqual([
        { kind: "write", now: "mine", over: "one\ntwo" },
        { kind: "write", now: "mine", over: "fresh" },
      ]);
      expect(await read()).toEqual({ language: "chart", source: "mine", asks: false });
    });

    it("is not busy for a proposal after a refusal as changed", async () => {
      pluginBlock.mockResolvedValueOnce("fresh");
      render(<BlockWindow shown={shown()} />);
      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });

      await act(async () => {
        await methods()["block.propose"].run({ source: "other" });
      });
    });

    it("keeps one failure for another: Rust failing says failed, with its notice, and not changed", async () => {
      pluginBlock.mockRejectedValueOnce(new Error("pieceMoved"));
      render(<BlockWindow shown={shown()} />);

      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "failed" });

      expect(await read()).toEqual({ language: "chart", source: "one\ntwo", asks: false });
      expect(await screen.findByRole("alert")).toBeTruthy();
    });

    it("leaves a notice alone when refused as changed, and writes over it once told what the fence says", async () => {
      pluginBlock.mockRejectedValueOnce(new Error("moved")).mockResolvedValueOnce("fresh");
      render(<BlockWindow shown={shown()} />);
      await write({ source: "a" }).catch(() => {});
      expect(await screen.findByRole("alert")).toBeTruthy();

      await expect(write({ source: "b" })).rejects.toMatchObject({ code: "changed" });
      await read();
      await write({ source: "b" });

      expect(await read()).toEqual({ language: "chart", source: "b", asks: false });
    });

    it("tells Rust over what it knows the block to say when the person accepts, and updates it", async () => {
      pluginBlock.mockResolvedValueOnce("fresh");
      const { container } = render(<BlockWindow shown={shown()} />);
      await expect(write({ source: "mine" })).rejects.toMatchObject({ code: "changed" });
      await act(async () => {
        await methods()["block.propose"].run({ source: "fresh\nmore" });
      });

      await accepted(container);

      expect(pluginBlock).toHaveBeenLastCalledWith({
        kind: "accept",
        now: "fresh\nmore",
        over: "fresh",
      });
      expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
        answer: "done",
        source: "fresh\nmore",
      });
      expect(await read()).toEqual({ language: "chart", source: "fresh\nmore", asks: false });
    });

    it("tells the plugin it failed when Rust refuses the accept as moved, and keeps its words", async () => {
      pluginBlock.mockRejectedValueOnce(new Error("pieceMoved"));
      const { container } = render(<BlockWindow shown={shown()} />);
      await act(async () => {
        await methods()["block.propose"].run({ source: "q" });
      });

      await accepted(container);

      expect(pluginBlock).toHaveBeenCalledWith({ kind: "accept", now: "q", over: "one\ntwo" });
      expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
        answer: "failed",
        source: "one\ntwo",
      });
      expect(await read()).toEqual({ language: "chart", source: "one\ntwo", asks: false });
      expect(await screen.findByRole("alert")).toBeTruthy();
    });
  });

  describe("after the person decided", () => {
    const propose = async (words: string) =>
      act(async () => {
        await methods()["block.propose"].run({ source: words });
      });

    it("says the accepted words in block.get and writes over them without one", async () => {
      const { container } = render(<BlockWindow shown={shown()} />);
      await propose("three");
      await accepted(container);

      await methods()["block.update"].run({ source: "four" });

      expect(pluginBlock).toHaveBeenLastCalledWith({ kind: "write", now: "four", over: "three" });
      await propose("five");
      await accepted(container);
      expect(await methods()["block.get"].run(undefined)).toMatchObject({ source: "five" });
    });

    it("writes over the words a refusal told, when the fence had changed meanwhile", async () => {
      pluginBlock.mockResolvedValueOnce("moved");
      const { container } = render(<BlockWindow shown={shown()} />);
      await propose("three");
      await accepted(container);
      const refuse = buttons(container)[0];
      await act(async () => refuse.click());

      await methods()["block.update"].run({ source: "four" });

      expect(pluginBlock).toHaveBeenLastCalledWith({ kind: "write", now: "four", over: "moved" });
      expect(await methods()["block.get"].run(undefined)).toMatchObject({ source: "four" });
    });
  });

  it("refuses an argument it does not know as invalid, in each of its methods", async () => {
    render(<BlockWindow shown={shown()} />);

    for (const [method, args] of [
      ["block.get", { id: 1 }],
      ["block.update", { source: "a", more: 1 }],
      ["block.propose", { source: "a", more: 1 }],
      ["block.hold", { source: null, more: 1 }],
    ] as const)
      for (const wrong of [args, [], "x", 3])
        await expect(methods()[method].run(wrong)).rejects.toMatchObject({ code: "invalid" });

    expect(pluginBlock).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("offers save, which asks for the person to have just acted", async () => {
    render(<BlockWindow shown={shown()} />);

    expect(methods()["ui.save"].permission).toBe("ui.save");
    await expect(
      methods()["ui.save"].run({ name: "a", kind: "txt", text: "x" }),
    ).rejects.toMatchObject({ code: "denied" });
  });

  describe("ui.copy in its window", () => {
    const press = () => mounts[0].wiring.onActed?.();
    const copy = () => methods()["ui.copy"].run({ text: "x" });

    it("copies once for each gesture in its frame, under its permission", async () => {
      render(<BlockWindow shown={shown()} />);

      expect(methods()["ui.copy"].permission).toBe("ui.copy");
      await expect(copy()).rejects.toMatchObject({ code: "denied" });
      expect(pluginCopy).not.toHaveBeenCalled();
      press();
      await copy();
      await expect(copy()).rejects.toMatchObject({ code: "denied" });
      expect(pluginCopy).toHaveBeenCalledExactlyOnceWith("charts", { text: "x" });
      press();
      await copy();
      expect(pluginCopy).toHaveBeenCalledTimes(2);
    });

    it("never copies for a gesture in a block of the page, nor lends its own to one", async () => {
      render(<BlockWindow shown={shown()} />);
      pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"])]);
      const inBlock = () => mounts[1].wiring.methods["ui.copy"].run({ text: "x" });

      mounts[1].wiring.onActed?.();
      await expect(copy()).rejects.toMatchObject({ code: "denied" });
      await inBlock();
      press();
      await expect(inBlock()).rejects.toMatchObject({ code: "denied" });
      expect(pluginCopy).toHaveBeenCalledTimes(1);
    });

    it("is denied once the window is gone, whatever the person pressed", async () => {
      const view = render(<BlockWindow shown={shown()} />);
      const gone = methods()["ui.copy"];
      view.unmount();
      press();

      await expect(gone.run({ text: "x" })).rejects.toMatchObject({ code: "denied" });

      expect(pluginCopy).not.toHaveBeenCalled();
    });
  });

  describe("ui.save in its window", () => {
    const press = () => mounts[0].wiring.onActed?.();
    const save = (args: unknown) => methods()["ui.save"].run(args);
    const pressedSave = (args: unknown) => {
      press();
      return save(args);
    };

    it("names a file the plugin did not name after the document and which of its blocks it is", async () => {
      pluginBlockOrder.mockResolvedValue(2);
      render(<BlockWindow shown={shown()} />);

      await pressedSave({ kind: "txt", text: "x" });

      expect(pluginSave).toHaveBeenCalledWith("charts", "Doc-3", "txt", expect.any(Array));
    });

    it("names the first block of the plugin as the document alone", async () => {
      render(<BlockWindow shown={shown()} />);

      await pressedSave({ kind: "txt", text: "x" });

      expect(pluginSave.mock.calls[0][1]).toBe("Doc");
    });

    it("falls back to the first block when Rust cannot say which it is", async () => {
      pluginBlockOrder.mockRejectedValue(new Error("gone"));
      render(<BlockWindow shown={shown()} />);

      await pressedSave({ kind: "txt", text: "x" });

      expect(pluginSave.mock.calls[0][1]).toBe("Doc");
    });

    it("keeps the name the plugin gives, and asks Rust nothing", async () => {
      render(<BlockWindow shown={shown()} />);

      await pressedSave({ name: "mine", kind: "txt", text: "x" });

      expect(pluginSave.mock.calls[0][1]).toBe("mine");
      expect(pluginBlockOrder).not.toHaveBeenCalled();
    });

    it("is denied without a press, and asks Rust nothing", async () => {
      render(<BlockWindow shown={shown()} />);

      await expect(save({ kind: "txt", text: "x" })).rejects.toMatchObject({ code: "denied" });

      expect(pluginBlockOrder).not.toHaveBeenCalled();
      expect(pluginSave).not.toHaveBeenCalled();
    });

    it("saves once for each gesture in its frame", async () => {
      render(<BlockWindow shown={shown()} />);
      const asked = { kind: "txt", text: "x" };

      await pressedSave(asked);
      await expect(save(asked)).rejects.toMatchObject({ code: "denied" });
      expect(pluginSave).toHaveBeenCalledTimes(1);

      await pressedSave(asked);
      expect(pluginSave).toHaveBeenCalledTimes(2);
    });

    it("never saves for a gesture in a block of the page, nor lends its own to one", async () => {
      render(<BlockWindow shown={shown()} />);
      pluginBlocks(pageDoc(FENCE("0-5")), [plugin(["ui.blocks"])]);
      const asked = { name: "a", kind: "txt", text: "x" };
      const inBlock = () => mounts[1].wiring.methods["ui.save"].run(asked);

      mounts[1].wiring.onActed?.();
      await expect(save(asked)).rejects.toMatchObject({ code: "denied" });
      await inBlock();
      press();
      await expect(inBlock()).rejects.toMatchObject({ code: "denied" });
      expect(pluginSave).toHaveBeenCalledTimes(1);
    });

    it("is denied once the window is gone, whatever the person pressed", async () => {
      const view = render(<BlockWindow shown={shown()} />);
      const gone = methods()["ui.save"];
      view.unmount();
      press();

      await expect(gone.run({ kind: "txt", text: "x" })).rejects.toMatchObject({ code: "denied" });

      expect(pluginSave).not.toHaveBeenCalled();
    });

    it("names the file after the title of the document with what a file cannot hold taken out", async () => {
      render(<BlockWindow shown={{ ...shown(), paper: { ...shown().paper, title: "A/B: C" } }} />);

      await pressedSave({ kind: "txt", text: "x" });

      expect(pluginSave.mock.calls[0][1]).toBe("AB C");
    });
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
    expect(screen.getByText("Spoken chart · Doc")).toBeTruthy();
    expect(screen.getByText("Spoken charts")).toBeTruthy();
  });

  it("stops the frame when the window goes", () => {
    const { unmount } = render(<BlockWindow shown={shown()} />);
    unmount();
    expect(mounts[0].stop).toHaveBeenCalled();
  });
});

describe("BlockWindow over an agent's own file", () => {
  const shown = (asks = true): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source: "one\ntwo",
    language: "chart",
    window: "window.html",
    plugin: plugin(["ui.blocks", "blocks.write"], "window.html"),
    asks,
  });
  const methods = () => mounts[0].wiring.methods;
  const buttons = (container: HTMLElement) =>
    Array.from(container.querySelectorAll(".tisty-own button")) as HTMLButtonElement[];
  const refuse = (container: HTMLElement) =>
    buttons(container).find(
      (one) => one.textContent === t("pluginBlockRefuse"),
    ) as HTMLButtonElement;
  const proposed = async (words: string) =>
    act(async () => {
      await methods()["block.propose"].run({ source: words });
    });

  it("says in block.get that it asks, and that it does not when it does not", async () => {
    render(<BlockWindow shown={shown()} />);
    expect(await methods()["block.get"].run(undefined)).toEqual({
      language: "chart",
      source: "one\ntwo",
      asks: true,
    });
    cleanup();
    mounts.length = 0;
    render(<BlockWindow shown={shown(false)} />);
    expect(await methods()["block.get"].run(undefined)).toMatchObject({ asks: false });
  });

  it("refuses block.update as unfit by what the block is, without calling Rust", async () => {
    render(<BlockWindow shown={shown()} />);
    const write = methods()["block.update"];
    await expect(write.run({ source: "new" })).rejects.toMatchObject({
      code: "unfit",
      data: { cause: "change" },
    });
    await expect(write.run({ source: "new", over: "one\ntwo" })).rejects.toMatchObject({
      code: "invalid",
    });
    expect(pluginBlock).not.toHaveBeenCalled();
    expect(await methods()["block.get"].run(undefined)).toMatchObject({ source: "one\ntwo" });
  });

  it("keeps accepting off for the first 700 ms of each proposal, while refusing works at once", async () => {
    vi.useFakeTimers();
    try {
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      expect(accepting(container).disabled).toBe(true);
      await act(async () => accepting(container).click());
      expect(pluginBlock).not.toHaveBeenCalled();
      await act(async () => void vi.advanceTimersByTime(699));
      expect(accepting(container).disabled).toBe(true);
      await act(async () => void vi.advanceTimersByTime(1));
      expect(accepting(container).disabled).toBe(false);
      await act(async () => refuse(container).click());
      await proposed("one\nfour");
      expect(accepting(container).disabled).toBe(true);
      await act(async () => void vi.advanceTimersByTime(700));
      expect(accepting(container).disabled).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it("lets the person refuse before accepting is armed", async () => {
    vi.useFakeTimers();
    try {
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      expect(refuse(container).disabled).toBe(false);
      await act(async () => refuse(container).click());
      expect(mounts[0].call).toHaveBeenCalledExactlyOnceWith("block.decided", {
        answer: "declined",
        source: "one\ntwo",
      });
    } finally {
      vi.useRealTimers();
    }
  });

  it("a refused write leaves it free to propose", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await expect(methods()["block.update"].run({ source: "new" })).rejects.toBeInstanceOf(
      BridgeRefusal,
    );
    await proposed("one\nthree");
    expect(container.querySelector(".tisty-own")).not.toBeNull();
  });

  it("is a refusal of write only: a proposal is accepted through Tisty's own dialog as ever", async () => {
    const { container } = render(<BlockWindow shown={shown()} />);
    await proposed("one\nthree");
    await accepted(container);
    expect(pluginBlock).toHaveBeenCalledExactlyOnceWith({
      kind: "accept",
      now: "one\nthree",
      over: "one\ntwo",
    });
    expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
      answer: "done",
      source: "one\nthree",
    });
  });

  describe("when the block changed while the person was deciding", () => {
    const MOVED = "one\nmoved";

    it("keeps the dialog open with the notice and the change against the new words", async () => {
      pluginBlock.mockResolvedValueOnce(MOVED);
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      expect(screen.queryByRole("alert")).toBeNull();

      await accepted(container);

      const own = container.querySelector(".tisty-own");
      expect(own).not.toBeNull();
      expect(screen.getByRole("alert").textContent).toBe(
        "The block changed in the document meanwhile. This is the change against what it says now.",
      );
      expect(own?.textContent).toContain("moved");
      expect(own?.textContent).toContain("three");
      expect(own?.textContent).not.toContain("two");
      expect(mounts[0].call).not.toHaveBeenCalled();
      expect(refuse(container).disabled).toBe(false);
      expect(accepting(container).disabled).toBe(true);
      expect(await methods()["block.get"].run(undefined)).toMatchObject({ source: MOVED });
    });

    it("waits 700 ms again after it moved, and a press before that writes nothing", async () => {
      vi.useFakeTimers();
      try {
        pluginBlock.mockResolvedValueOnce(MOVED);
        const { container } = render(<BlockWindow shown={shown()} />);
        await proposed("one\nthree");
        await act(async () => void vi.advanceTimersByTime(700));
        await act(async () => accepting(container).click());
        expect(pluginBlock).toHaveBeenCalledTimes(1);
        expect(accepting(container).disabled).toBe(true);

        await act(async () => accepting(container).click());
        await act(async () => void vi.advanceTimersByTime(699));
        expect(accepting(container).disabled).toBe(true);
        await act(async () => accepting(container).click());
        expect(pluginBlock).toHaveBeenCalledTimes(1);
        expect(mounts[0].call).not.toHaveBeenCalled();

        await act(async () => void vi.advanceTimersByTime(1));
        expect(accepting(container).disabled).toBe(false);
        await act(async () => accepting(container).click());
        expect(pluginBlock).toHaveBeenCalledTimes(2);
        expect(pluginBlock).toHaveBeenLastCalledWith({
          kind: "accept",
          now: "one\nthree",
          over: MOVED,
        });
      } finally {
        vi.useRealTimers();
      }
    });

    it("a second accept sends the proposal over those words and tells the plugin it was accepted", async () => {
      pluginBlock.mockResolvedValueOnce(MOVED);
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      await accepted(container);

      await accepted(container);

      expect(pluginBlock).toHaveBeenCalledTimes(2);
      expect(pluginBlock).toHaveBeenLastCalledWith({
        kind: "accept",
        now: "one\nthree",
        over: MOVED,
      });
      expect(mounts[0].call).toHaveBeenCalledExactlyOnceWith("block.decided", {
        answer: "done",
        source: "one\nthree",
      });
      expect(container.querySelector(".tisty-own")).toBeNull();
      expect(await methods()["block.get"].run(undefined)).toMatchObject({
        source: "one\nthree",
      });
    });

    it("refusing after that tells the plugin it was not accepted, with the new words", async () => {
      pluginBlock.mockResolvedValueOnce(MOVED);
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      await accepted(container);

      await act(async () => refuse(container).click());

      expect(pluginBlock).toHaveBeenCalledTimes(1);
      expect(mounts[0].call).toHaveBeenCalledExactlyOnceWith("block.decided", {
        answer: "declined",
        source: MOVED,
      });
      expect(container.querySelector(".tisty-own")).toBeNull();
      expect(await methods()["block.get"].run(undefined)).toMatchObject({ source: MOVED });
    });

    it("can move again: a second answer of other words is compared once more", async () => {
      pluginBlock.mockResolvedValueOnce(MOVED).mockResolvedValueOnce("one\nagain");
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      await accepted(container);
      await accepted(container);

      expect(container.querySelector(".tisty-own")?.textContent).toContain("again");
      expect(mounts[0].call).not.toHaveBeenCalled();
      await accepted(container);
      expect(pluginBlock).toHaveBeenLastCalledWith({
        kind: "accept",
        now: "one\nthree",
        over: "one\nagain",
      });
      expect(mounts[0].call).toHaveBeenCalledWith("block.decided", {
        answer: "done",
        source: "one\nthree",
      });
    });

    it("says nothing of it in the next proposal, and keeps a write refused and one proposal at a time", async () => {
      pluginBlock.mockResolvedValueOnce(MOVED);
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      await accepted(container);
      await expect(methods()["block.propose"].run({ source: "x" })).rejects.toMatchObject({
        message: expect.stringContaining("busy"),
      });
      await expect(methods()["block.update"].run({ source: "x" })).rejects.toMatchObject({
        code: "unfit",
      });
      await act(async () => refuse(container).click());
      expect(screen.queryByRole("alert")).toBeNull();

      await proposed("one\nfour");

      expect(screen.queryByRole("alert")).toBeNull();
      expect(container.querySelector(".tisty-own")?.textContent).toContain("four");
    });

    it("does not take a plain accept for a move", async () => {
      const { container } = render(<BlockWindow shown={shown()} />);
      await proposed("one\nthree");
      await accepted(container);
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});

describe("BlockWindow when its plugin stops and runs again", () => {
  const shown = (source = "one"): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source,
    language: "chart",
    window: "window.html",
    plugin: plugin(["ui.blocks"], "window.html"),
    asks: false,
  });
  const releases: (() => void)[] = [];
  const heldAsFrameDoes = () => {
    const { bridge } = mounts[mounts.length - 1];
    releases.push(held("charts", () => (bridge as Bridge).stop()));
    return bridge;
  };
  const changed = (id: string, stopped: boolean) =>
    act(async () => tells("pluginsChanged", { plugin: id, taken: null, stopped }));
  const alerts = () => screen.queryAllByRole("alert").map((one) => one.textContent);

  beforeEach(() => {
    framing.overAPort = true;
  });
  afterEach(() => {
    for (const release of releases.splice(0)) release();
  });

  it("lets go of its frame and says so when its own plugin stops", async () => {
    render(<BlockWindow shown={shown()} />);
    const bridge = heldAsFrameDoes();

    await changed("charts", true);

    expect(bridge.stopped).toBe(true);
    expect(alerts()).toEqual([expect.stringMatching(/stopped, so this window no longer answers/)]);
  });

  it("does nothing when another plugin stops", async () => {
    render(<BlockWindow shown={shown()} />);
    const bridge = heldAsFrameDoes();

    await changed("other", true);

    expect(bridge.stopped).toBe(false);
    expect(alerts()).toEqual([]);
  });

  it("leaves a running frame alone when its plugin only changes", async () => {
    const onAgain = vi.fn();
    render(<BlockWindow shown={shown()} onAgain={onAgain} />);
    const bridge = heldAsFrameDoes();

    await changed("charts", false);

    expect(bridge.stopped).toBe(false);
    expect(onAgain).not.toHaveBeenCalled();
    expect(mounts).toHaveLength(1);
  });

  it("asks for what it shows anew once its plugin runs again, and mounts it", async () => {
    const onAgain = vi.fn();
    const { rerender } = render(<BlockWindow shown={shown()} onAgain={onAgain} />);
    heldAsFrameDoes();
    await changed("charts", true);

    await changed("other", false);
    expect(onAgain).not.toHaveBeenCalled();
    await changed("charts", false);
    expect(onAgain).toHaveBeenCalledTimes(1);

    rerender(<BlockWindow shown={shown("two")} onAgain={onAgain} />);
    expect(mounts).toHaveLength(2);
    expect(mounts[1].bridge.stopped).toBe(false);
    expect(alerts()).toEqual([]);
    await expect(mounts[1].wiring.methods["block.get"].run(undefined)).resolves.toMatchObject({
      source: "two",
    });
  });

  it("keeps saying what was left after its plugin runs again", async () => {
    const onAgain = vi.fn();
    const { rerender } = render(<BlockWindow shown={shown()} onAgain={onAgain} />);
    heldAsFrameDoes();
    await act(async () => {
      await mounts[0].wiring.methods["block.hold"].run({ source: "words" });
    });
    await changed("charts", true);
    await changed("charts", false);

    rerender(<BlockWindow shown={shown("two")} onAgain={onAgain} />);

    expect(mounts).toHaveLength(2);
    expect(alerts()).toEqual([expect.stringMatching(/stopped\. Copy what you had not saved/)]);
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
    asks: false,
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
    expect(screen.getByRole("alert").textContent).toMatch(/stopped\. Copy what you had not saved/);
  });

  const left = () => renderHook(() => useUnlanded()).result.current;
  const holds = (source: string | null) =>
    act(async () => {
      await hold().run({ source });
    });
  const stops = () => act(async () => stopped()());

  it("keeps the last words held when the plugin stops, to copy them here and in the main window", async () => {
    render(<BlockWindow shown={shown()} />);
    await holds("older words");
    await holds("last words");
    await stops();

    expect(left()).toEqual([{ plugin: "charts", name: "Charts", words: "last words", over: null }]);
    await act(async () => screen.getByRole("button", { name: "Copy" }).click());
    expect(writeText).toHaveBeenCalledExactlyOnceWith("last words");
    expect(screen.getByRole("button", { name: "Copied" })).toBeTruthy();
  });

  it("offers the words again when they could not be copied", async () => {
    writeText.mockRejectedValue(new Error("busy"));
    render(<BlockWindow shown={shown()} />);
    await holds("words");
    await stops();

    await act(async () => screen.getByRole("button", { name: "Copy" }).click());

    expect(screen.getByRole("button", { name: "Copy" })).toBeTruthy();
  });

  it("leaves nothing to copy of what was saved, nor of words the page could not hand over", async () => {
    render(<BlockWindow shown={shown()} />);
    await holds("words");
    await holds(null);
    await stops();
    expect(left()).toEqual([]);
    expect(screen.queryByRole("button", { name: "Copy" })).toBeNull();

    cleanup();
    reset();
    render(<BlockWindow shown={shown()} />);
    await holds("");
    await stops();
    expect(left()).toEqual([]);
    expect(screen.getByRole("alert").textContent).toMatch(/what you had not saved .* was lost/);
  });

  it("says lost what was being typed when the text it has is the one already saved", async () => {
    render(<BlockWindow shown={shown()} />);
    await holds("one\n");
    await stops();

    expect(left()).toEqual([]);
    expect(screen.queryByRole("button", { name: "Copy" })).toBeNull();
    expect(screen.getByRole("alert").textContent).toMatch(/what you had not saved .* was lost/);
  });

  it("goes on asking before it closes while there is no other copy of the words", async () => {
    const full = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("full");
    });
    render(<BlockWindow shown={shown()} />);
    await holds("words");
    await stops();
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);

    await act(async () => screen.getByRole("button", { name: "Copy" }).click());

    expect(told()).toEqual([
      { kind: "unsaved", unsaved: true },
      { kind: "unsaved", unsaved: false },
    ]);
    full.mockRestore();
  });

  it("leaves nothing to copy once a write already on its way lands the same words", async () => {
    let lands = (_: null) => {};
    pluginBlock.mockImplementation((asked: { kind: string }) =>
      asked.kind === "write"
        ? new Promise((done) => {
            lands = done;
          })
        : Promise.resolve(null),
    );
    render(<BlockWindow shown={shown()} />);
    await holds("words");
    const writing = mounts[0].wiring.methods["block.update"].run({ source: "words" });
    await stops();
    expect(left()).toHaveLength(1);

    await act(async () => {
      lands(null);
      await writing;
    });

    expect(left()).toEqual([]);
    expect(screen.getByRole("alert").textContent).toMatch(/stopped, so this window no longer/);
    expect(screen.queryByRole("button", { name: "Copy" })).toBeNull();
  });

  it("says that the plugin stopped, with nothing lost when it held nothing, and nothing as the window goes", async () => {
    const { unmount } = render(<BlockWindow shown={shown()} />);
    expect(screen.queryByRole("alert")).toBeNull();
    const last = stopped();
    act(() => last("silent"));
    expect(screen.getByRole("alert").textContent).toMatch(/stopped, so this window no longer/);
    unmount();
    expect(() => last()).not.toThrow();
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
