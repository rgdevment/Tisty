import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const rust = vi.hoisted(() => ({
  lent: {} as Record<string, string[]>,
  asked: [] as string[][],
  fails: false,
  waits: null as null | Promise<void>,
}));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
  pluginBlocksLent: async (files: string[]) => {
    rust.asked.push(files);
    await rust.waits;
    if (rust.fails) throw new Error("no");
    return { ...rust.lent };
  },
}));

const mounted: string[] = [];
const got: unknown[] = [];
vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: (
    into: HTMLElement,
    plugin: { id: string },
    { methods }: { methods: Record<string, { run(args: unknown): Promise<unknown> }> },
  ) => {
    mounted.push(plugin.id);
    void methods["block.get"]?.run(null).then((said) => got.push(said));
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const stop = vi.fn();
    return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
  },
}));

import { pluginBlocks, pluginBlocksAgain } from "../plugins/blocks";
import { setOpen } from "../plugins/host";
import {
  ANSWERS_WITHIN_MS,
  LENDING_CHANGED,
  lentAnywhere,
  lentIn,
  useLending,
} from "../plugins/lending";
import { type Reaching, worn } from "../ui/dressing";

const drawing = (id: string, more: object = {}): OpenPlugin => ({
  id,
  name: id,
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: id, title: id, entry: "b.html" }],
  },
  ...more,
});
const official = drawing("diagrams", { lentEverywhere: true });
const community = drawing("charts");

const ids = (plugins: readonly OpenPlugin[]) => plugins.map((one) => one.id);
const fence = (language: string) =>
  `<figure class="code"><pre><code class="language-${language}">secret ${language}</code></pre></figure>`;
const page = () => {
  const doc = document.implementation.createHTMLDocument("x");
  doc.body.innerHTML = `<article class="page">${fence("charts")}${fence("diagrams")}</article>`;
  return doc;
};
const codes = (doc: Document) =>
  Array.from(doc.querySelectorAll("figure.code code"), (one) => one.textContent);

beforeEach(() => {
  rust.lent = {};
  rust.asked = [];
  rust.fails = false;
  rust.waits = null;
  mounted.length = 0;
  got.length = 0;
  setOpen([community, official]);
});
afterEach(() => {
  vi.useRealTimers();
  setOpen(null);
});

describe("whom the blocks of a document go to", () => {
  it("is asked once for all of them, and Tisty's own are in each", async () => {
    rust.lent = { open: ["charts"], diary: [] };
    const to = await lentIn(["open", "diary"]);
    expect(rust.asked).toEqual([["open", "diary"]]);
    expect(ids(to("open"))).toEqual(["charts", "diagrams"]);
    expect(ids(to("diary"))).toEqual(["diagrams"]);
    expect(ids(to("nobody knows it"))).toEqual(["diagrams"]);
    expect(ids(to(undefined))).toEqual(["diagrams"]);
  });

  it("is Tisty's own alone when the answer fails", async () => {
    rust.fails = true;
    rust.lent = { open: ["charts"] };
    expect(ids((await lentIn(["open"]))("open"))).toEqual(["diagrams"]);
    expect(ids(lentAnywhere())).toEqual(["diagrams"]);
  });

  it("is not asked with none but Tisty's own drawing blocks", async () => {
    setOpen([official, drawing("quiet", { granted: [] })]);
    expect(ids((await lentIn(["open"]))("open"))).toEqual(["diagrams"]);
    const { result } = renderHook(() => useLending("open"));
    await act(() => result.current.known());
    expect(rust.asked).toEqual([]);
  });
});

describe("a page shown", () => {
  it("asks once for its document, and is known before it is drawn", async () => {
    rust.lent = { open: ["charts"] };
    const { result, rerender } = renderHook(() => useLending("open"));
    expect(ids(result.current.plugins)).toEqual(["diagrams"]);
    await act(() => result.current.known());
    expect(ids(result.current.plugins)).toEqual(["charts", "diagrams"]);
    const same = result.current.plugins;
    rerender();
    expect(result.current.plugins).toBe(same);
    expect(rust.asked).toEqual([["open"]]);
  });

  it("asks nothing where it is of no document", async () => {
    const { result } = renderHook(() => useLending(undefined));
    await act(() => result.current.known());
    expect(rust.asked).toEqual([]);
    expect(ids(result.current.plugins)).toEqual(["diagrams"]);
  });

  it("asks again when something changes, and takes back what it lent", async () => {
    rust.lent = { open: ["charts"] };
    const { result } = renderHook(() => useLending("open"));
    await waitFor(() => expect(ids(result.current.plugins)).toEqual(["charts", "diagrams"]));
    rust.lent = { open: [] };
    act(() => void window.dispatchEvent(new Event(LENDING_CHANGED)));
    await waitFor(() => expect(ids(result.current.plugins)).toEqual(["diagrams"]));
    expect(rust.asked).toHaveLength(2);
  });

  it("lends nothing of the last document to the next one while Rust answers", async () => {
    rust.lent = { open: ["charts"], diary: [] };
    const { result, rerender } = renderHook(({ file }) => useLending(file), {
      initialProps: { file: "open" },
    });
    await waitFor(() => expect(ids(result.current.plugins)).toEqual(["charts", "diagrams"]));
    rust.waits = new Promise(() => {});
    rerender({ file: "diary" });
    expect(ids(result.current.plugins)).toEqual(["diagrams"]);
  });

  it("waits no longer than its time for an answer that does not come", async () => {
    vi.useFakeTimers();
    rust.waits = new Promise(() => {});
    const { result } = renderHook(() => useLending("open"));
    const known = vi.fn();
    void result.current.known().then(known);
    await vi.advanceTimersByTimeAsync(ANSWERS_WITHIN_MS - 1);
    expect(known).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(known).toHaveBeenCalled();
    expect(ids(result.current.plugins)).toEqual(["diagrams"]);
  });
});

describe("the words of a block that is not lent", () => {
  const reach = (lent?: readonly OpenPlugin[]): Reaching => ({
    body: "",
    onDoc: () => {},
    ...(lent && { lent }),
  });

  it("stay as code and reach no frame, while Tisty's own is drawn", async () => {
    for (const lent of [[official], undefined]) {
      mounted.length = 0;
      got.length = 0;
      const doc = page();
      worn(doc, () => true, reach(lent));
      await vi.waitFor(() => expect(mounted).toEqual(["diagrams"]));
      await Promise.resolve();
      expect(codes(doc)).toEqual(["secret charts"]);
      expect(JSON.stringify(got)).not.toContain("secret charts");
    }
  });

  it("come back as code when the document stops being lent, and Tisty's own stays as it was", () => {
    const doc = page();
    pluginBlocks(doc, [community, official]);
    const kept = doc.querySelector('[data-language="diagrams"]');
    expect(codes(doc)).toEqual([]);
    pluginBlocksAgain(doc, [official]);
    expect(codes(doc)).toEqual(["secret charts"]);
    expect(doc.querySelector('[data-language="diagrams"]')).toBe(kept);
    expect(mounted).toEqual(["charts", "diagrams"]);
  });
});
