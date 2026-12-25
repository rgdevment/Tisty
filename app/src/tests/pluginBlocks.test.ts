import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
  pluginSave: vi.fn().mockResolvedValue({ answer: "done" }),
  pluginCopy: vi.fn().mockResolvedValue(null),
}));
const configure = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: configure }));

const mounts: {
  into: HTMLElement;
  plugin: { id: string; entry?: string };
  wiring: {
    methods: Record<string, { permission: string; run(a: unknown): Promise<unknown> }>;
    grants: Grants;
    onActed?: () => void;
  };
  look: unknown;
  frame: HTMLIFrameElement;
  stop: ReturnType<typeof vi.fn>;
  bridge: { stopped: boolean };
}[] = [];

vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (
        into: HTMLElement,
        plugin: { id: string; entry?: string },
        given: { methods: Record<string, never>; grants: Grants },
        look: unknown,
      ) => {
        const wiring = { ...given, methods: { ...given.methods } };
        const frame = into.ownerDocument.createElement("iframe");
        into.append(frame);
        const stop = vi.fn();
        const bridge = { call: vi.fn(), stop, stopped: false };
        mounts.push({ into, plugin, wiring, look, frame, stop, bridge });
        return { frame, bridge, stop };
      },
    ),
  };
});

import { pluginCopy, pluginSave } from "../api/plugins";
import { fill } from "../locales";
import {
  BLOCK_DRAWN,
  blockChanged,
  blockOpens,
  blockShot,
  blockSourceOf,
  blocksAlike,
  blockWords,
  holdsPluginBlock,
  languageOf,
  MOST_LIVE,
  pluginBlocks,
  pluginBlocksAgain,
} from "../plugins/blocks";
import { BridgeRefusal, type Grants, type Methods, openBridge } from "../plugins/bridge";
import { mountPlugin } from "../plugins/frame";
import { GESTURE_MS } from "../plugins/gesture";
import { forgetLacking, useLacking } from "../plugins/lacking";
import { setOpener } from "../plugins/opening";
import { DOUBLE_MS, wired } from "../ui/dressing";

const plugin = (id: string, granted: string[], language = "chart"): OpenPlugin => ({
  id,
  name: id,
  granted,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language, title: `Title ${id}`, entry: "ui/block.html" }],
  },
});

const good = plugin("charts", ["ui.blocks"]);
const FENCE = (lang: string, src = "a < b") =>
  `<figure class="code extra" data-at="3-20"><pre><code class="language-${lang}">${src.replace(/</g, "&lt;")}</code></pre></figure>`;

const pageDoc = (html: string) => {
  const doc = document.implementation.createHTMLDocument("x");
  doc.body.innerHTML = html;
  return doc;
};

beforeEach(() => {
  mounts.length = 0;
});
afterEach(() => {
  setOpener(null);
  document.body.innerHTML = "";
});

const code = (html: string) => {
  const el = document.createElement("div");
  el.innerHTML = html;
  return el.querySelector("code") as Element;
};

describe("languageOf", () => {
  it("reads plain, colon and dash languages", () => {
    expect(languageOf(code('<code class="language-chart"></code>'))).toBe("chart");
    expect(languageOf(code('<code class="x language-a:b"></code>'))).toBe("a:b");
    expect(languageOf(code('<code class="language-my-lang"></code>'))).toBe("my-lang");
  });
  it("is undefined without a language", () => {
    expect(languageOf(code('<code class="x"></code>'))).toBeUndefined();
    expect(languageOf(code("<code></code>"))).toBeUndefined();
  });
});

describe("pluginBlocks", () => {
  it("draws a declared fence in the page's own document", () => {
    const doc = pageDoc(FENCE("chart"));
    const lent = pluginBlocks(doc, [good]);
    expect(lent).toHaveLength(1);
    expect(doc.querySelector("figure.code")).toBeNull();
    const drawn = doc.querySelector("figure.plugin-block") as HTMLElement;
    expect(drawn.className).toBe("plugin-block extra");
    expect(drawn.getAttribute("data-at")).toBe("3-20");
    expect(drawn.dataset.language).toBe("chart");
    expect(blockSourceOf(drawn)).toEqual({ language: "chart", source: "a < b" });
    expect(mounts[0].plugin).toEqual({ id: "charts", page: "block", entry: "ui/block.html" });
    expect(mounts[0].look).toBe(doc.documentElement);
    expect(mounts[0].into).toBe(drawn);
    expect(mounts[0].frame.ownerDocument).toBe(doc);
    expect(mounts[0].frame.getAttribute("aria-label")).toBe("Title charts");
    expect(mounts[0].frame.hasAttribute("title")).toBe(false);
    expect(mounts[0].frame.style.height).toBe("40px");
  });

  it("keeps the mark of a comparison on the figure that stands for the block", () => {
    const marked = (change: string) =>
      FENCE("chart").replace("<figure", `<figure data-change="${change}"`);
    const doc = pageDoc(marked("gone") + marked("came") + FENCE("chart"));
    pluginBlocks(doc, [good]);
    const drawn = Array.from(doc.querySelectorAll("figure.plugin-block"), (one) =>
      one.getAttribute("data-change"),
    );
    expect(drawn).toEqual(["gone", "came", null]);
  });

  it("leaves undeclared fences and plugins without ui.blocks as code", () => {
    const doc = pageDoc(FENCE("rust") + FENCE("chart"));
    expect(pluginBlocks(doc, [plugin("p", [])])).toEqual([]);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(2);
    expect(pluginBlocks(doc, [good])).toHaveLength(1);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(1);
    expect(pluginBlocks(doc, [])).toEqual([]);
  });

  it("returns one lending per block and drop stops it", () => {
    const doc = pageDoc(FENCE("chart") + FENCE("chart", "b"));
    const lent = pluginBlocks(doc, [good]);
    expect(lent).toHaveLength(2);
    lent[0].drop();
    expect(mounts[0].stop).toHaveBeenCalledTimes(1);
    expect(mounts[1].stop).not.toHaveBeenCalled();
    lent[0].retheme();
    lent[0].shade?.(true as never);
  });

  it("block.get answers language and source, only with its permission", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const m = mounts[0].wiring.methods["block.get"];
    expect(m.permission).toBe("ui.blocks");
    expect(await m.run(undefined)).toEqual({ language: "chart", source: "a < b", opens: false });
  });

  it.each(["linked.status", "linked.read", "linked.write", "linked.resolve"])(
    "lets a block's page call linked.check with %s alone",
    async (permission) => {
      const { pluginCall } = await import("../api/plugins");
      vi.mocked(pluginCall).mockClear();
      pluginBlocks(pageDoc(FENCE("chart")), [plugin("charts", ["ui.blocks", permission])]);
      const channel = new MessageChannel();
      openBridge(channel.port1, {
        methods: mounts[0].wiring.methods as Methods,
        grants: mounts[0].wiring.grants,
        onStopped: () => undefined,
      });
      const reply = new Promise((done) => {
        channel.port2.onmessage = (event) => done(JSON.parse(event.data));
      });
      channel.port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "linked.check" }));

      await expect(reply).resolves.toHaveProperty("result");
      expect(pluginCall).toHaveBeenCalledExactlyOnceWith("charts", "linked.check", {}, "token");
      channel.port1.close();
      channel.port2.close();
    },
  );

  // Decided: a block gets the text of its own fence, written for its plugin, with no docs.read and nothing else of the document.
  it("block.get gives its own fence's text alone, without docs.read, and nothing of the rest of the document", async () => {
    const doc = pageDoc(
      `<h1 data-at="0-2">Secret title</h1><p data-at="2-3">Private words</p>${FENCE("chart", "mine")}${FENCE("chart", "other")}`,
    );
    const { pluginCall } = await import("../api/plugins");
    vi.mocked(pluginCall).mockClear();
    pluginBlocks(doc, [good]);
    expect(good.granted).not.toContain("docs.read");
    const answer = await mounts[0].wiring.methods["block.get"].run(undefined);
    expect(answer).toStrictEqual({
      language: "chart",
      source: "mine",
      opens: false,
    });
    const said = JSON.stringify(answer);
    for (const kept of ["Secret title", "Private words", "other", "3-20"])
      expect(said).not.toContain(kept);
    expect(pluginCall).not.toHaveBeenCalled();
    expect(await mounts[1].wiring.methods["block.get"].run(undefined)).toStrictEqual({
      language: "chart",
      source: "other",
      opens: false,
    });
  });

  it("block.resize clamps and refuses invalid", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const { frame, wiring } = mounts[0];
    const size = wiring.methods["block.resize"];
    expect(size.permission).toBe("ui.blocks");
    await size.run({ height: 100.2 });
    expect(frame.style.height).toBe("101px");
    await size.run({ height: 5 });
    expect(frame.style.height).toBe("40px");
    await size.run({ height: 99999 });
    expect(frame.style.height).toBe("12000px");
    for (const bad of [
      undefined,
      null,
      {},
      { height: "9" },
      { height: Number.NaN },
      { height: Infinity },
    ]) {
      await expect(size.run(bad)).rejects.toBeInstanceOf(BridgeRefusal);
    }
  });

  it("block.resize ignores a fourth climb within 250 ms but always allows shrinking", async () => {
    vi.useFakeTimers();
    try {
      const doc = pageDoc(FENCE("chart"));
      pluginBlocks(doc, [good]);
      const { frame, wiring } = mounts[0];
      const size = wiring.methods["block.resize"];
      for (const h of [100, 200, 300]) await size.run({ height: h });
      expect(frame.style.height).toBe("300px");
      await size.run({ height: 400 });
      expect(frame.style.height).toBe("300px");
      await size.run({ height: 50 });
      expect(frame.style.height).toBe("50px");
      vi.advanceTimersByTime(300);
      await size.run({ height: 400 });
      expect(frame.style.height).toBe("400px");
    } finally {
      vi.useRealTimers();
    }
  });

  it("offers save, which asks for the person to have just acted", async () => {
    pluginBlocks(pageDoc(FENCE("chart")), [good]);
    const save = mounts[0].wiring.methods["ui.save"];

    expect(save.permission).toBe("ui.save");
    await expect(save.run({ name: "a", kind: "txt", text: "x" })).rejects.toMatchObject({
      code: "denied",
    });
  });

  it("offers copy, and copies once for each gesture in that block, never for one in another", async () => {
    vi.mocked(pluginCopy).mockClear();
    pluginBlocks(pageDoc(FENCE("chart") + FENCE("chart")), [good]);
    const copy = (at: number) => mounts[at].wiring.methods["ui.copy"].run({ text: "x" });

    expect(mounts[0].wiring.methods["ui.copy"].permission).toBe("ui.copy");
    mounts[1].wiring.onActed?.();
    await expect(copy(0)).rejects.toMatchObject({ code: "denied" });
    expect(pluginCopy).not.toHaveBeenCalled();
    await copy(1);
    await expect(copy(1)).rejects.toMatchObject({ code: "denied" });
    expect(pluginCopy).toHaveBeenCalledExactlyOnceWith("charts", { text: "x" });
    mounts[1].wiring.onActed?.();
    await copy(1);
    expect(pluginCopy).toHaveBeenCalledTimes(2);
  });

  it("is denied a copy once the block is dropped, whatever the person pressed", async () => {
    vi.mocked(pluginCopy).mockClear();
    const [lent] = pluginBlocks(pageDoc(FENCE("chart")), [good]);
    lent.drop();
    mounts[0].wiring.onActed?.();

    await expect(mounts[0].wiring.methods["ui.copy"].run({ text: "x" })).rejects.toMatchObject({
      code: "denied",
    });
    expect(pluginCopy).not.toHaveBeenCalled();
  });

  it("ui.open works until dropped, then is refused silently", async () => {
    const opened = vi.fn();
    setOpener(() => ({ read: ["docs.get", "d1"], open: opened }));
    const doc = pageDoc(FENCE("chart") + FENCE("chart"));
    const lent = pluginBlocks(doc, [good]);
    const open = (at: number) =>
      mounts[at].wiring.methods["ui.open"].run({ kind: "doc", id: "d1" });
    await open(0);
    expect(opened).toHaveBeenCalledTimes(1);
    lent[1].drop();
    await open(1);
    expect(opened).toHaveBeenCalledTimes(1);
  });

  it("is denied a save once the block is dropped, whatever the person pressed", async () => {
    const [lent] = pluginBlocks(pageDoc(FENCE("chart")), [good]);
    lent.drop();
    mounts[0].wiring.onActed?.();

    await expect(
      mounts[0].wiring.methods["ui.save"].run({ name: "a", kind: "txt", text: "x" }),
    ).rejects.toMatchObject({ code: "denied" });
    expect(pluginSave).not.toHaveBeenCalled();
  });

  it("saves once for each gesture in that block, and never for one in another", async () => {
    vi.mocked(pluginSave).mockClear();
    pluginBlocks(pageDoc(FENCE("chart") + FENCE("chart")), [good]);
    const save = (at: number) =>
      mounts[at].wiring.methods["ui.save"].run({ name: "a", kind: "txt", text: "x" });

    mounts[1].wiring.onActed?.();
    await expect(save(0)).rejects.toMatchObject({ code: "denied" });
    expect(pluginSave).not.toHaveBeenCalled();
    await save(1);
    await expect(save(1)).rejects.toMatchObject({ code: "denied" });
    expect(pluginSave).toHaveBeenCalledTimes(1);
    mounts[1].wiring.onActed?.();
    await save(1);
    expect(pluginSave).toHaveBeenCalledTimes(2);
  });

  it("opens the plugin's own settings once for a gesture in that block and in no other", async () => {
    pluginBlocks(pageDoc(FENCE("chart") + FENCE("chart")), [good]);
    const open = (at: number) => mounts[at].wiring.methods["ui.open"].run({ kind: "settings" });
    await open(0);
    mounts[1].wiring.onActed?.();
    await open(0);
    expect(configure).not.toHaveBeenCalled();
    await open(1);
    await open(1);
    expect(configure).toHaveBeenCalledExactlyOnceWith("charts");
  });
});

describe("a block far from view", () => {
  it("is laid out all the same, alone or in a fold, and leaves the rest of the page to the sheet", () => {
    const doc = pageDoc(
      `<article class="page"><p>words</p>${FENCE("chart")}<details><summary>s</summary>${FENCE("chart")}</details></article>`,
    );

    pluginBlocks(doc, [good]);

    const tops = [...doc.querySelectorAll<HTMLElement>(".page > *")];
    expect(tops.map((one) => one.style.contentVisibility)).toEqual(["", "visible", "visible"]);
  });
});

describe("holdsPluginBlock", () => {
  const el = (html: string) => {
    const d = document.createElement("div");
    d.innerHTML = html;
    return d;
  };
  it("is true for or containing a plugin block", () => {
    expect(
      holdsPluginBlock(
        el('<figure class="plugin-block"></figure>').firstElementChild as Element,
        [],
      ),
    ).toBe(true);
    expect(holdsPluginBlock(el('<figure class="plugin-block"></figure>'), [])).toBe(true);
  });
  it("is true for a declared code, false otherwise", () => {
    expect(holdsPluginBlock(el(FENCE("chart")), [good])).toBe(true);
    expect(holdsPluginBlock(el(FENCE("chart")).querySelector("code") as Element, [good])).toBe(
      true,
    );
    expect(holdsPluginBlock(el(FENCE("rust")), [good])).toBe(false);
    expect(holdsPluginBlock(el(FENCE("chart")), [plugin("p", [])])).toBe(false);
    expect(holdsPluginBlock(el(FENCE("chart")), [])).toBe(false);
    expect(holdsPluginBlock(el("<p>x</p>"), [good])).toBe(false);
  });
});

describe("pluginBlocksAgain", () => {
  const placed = (lang: string, at: string, src: string) =>
    `<figure class="code" data-at="${at}"><pre><code class="language-${lang}" data-src="${src}">x</code></pre></figure>`;

  it("draws a block newly claimed and leaves the rest as code", () => {
    const doc = pageDoc(FENCE("chart") + FENCE("rust"));
    expect(pluginBlocksAgain(doc, [good])).toHaveLength(1);
    expect(doc.querySelectorAll("figure.plugin-block")).toHaveLength(1);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(1);
  });

  it("keeps the frame of a block still drawn by the same plugin", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const drawn = doc.querySelector("figure.plugin-block");

    expect(pluginBlocksAgain(doc, [{ ...good }])).toEqual([]);

    expect(doc.querySelector("figure.plugin-block")).toBe(drawn);
    expect(mounts).toHaveLength(1);
    expect(mounts[0].stop).not.toHaveBeenCalled();
  });

  it("draws a block anew when its frame was stopped and the same plugin is put back", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    mounts[0].bridge.stopped = true;

    expect(pluginBlocksAgain(doc, [good])).toHaveLength(1);

    expect(mounts).toHaveLength(2);
    expect(doc.querySelectorAll("figure.plugin-block")).toHaveLength(1);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(0);
  });

  it("reads as code again when its plugin is gone, with the frame stopped", () => {
    const doc = pageDoc(FENCE("chart", "a < b"));
    pluginBlocks(doc, [good]);

    expect(pluginBlocksAgain(doc, [])).toEqual([]);

    expect(doc.querySelector("figure.plugin-block")).toBeNull();
    const back = doc.querySelector("figure.code") as HTMLElement;
    expect(back.querySelector("code")?.textContent).toBe("a < b");
    expect(back.getAttribute("data-at")).toBe("3-20");
    expect(mounts[0].stop).toHaveBeenCalledTimes(1);
  });

  it("reads as code again when the plugin lost ui.blocks", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);

    pluginBlocksAgain(doc, [plugin("charts", [])]);

    expect(doc.querySelector("figure.plugin-block")).toBeNull();
    expect(doc.querySelectorAll("figure.code")).toHaveLength(1);
  });

  it("hands a block to another plugin that claims it now by drawing it anew", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);

    const lent = pluginBlocksAgain(doc, [plugin("others", ["ui.blocks"])]);

    expect(lent).toHaveLength(1);
    expect(mounts[0].stop).toHaveBeenCalledTimes(1);
    expect(mounts).toHaveLength(2);
    expect(mounts[1].plugin.id).toBe("others");
    expect(doc.querySelectorAll("figure.plugin-block")).toHaveLength(1);
  });

  it("draws it anew when the same plugin changed its version or its entry", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [{ ...good, print: "one" }]);

    pluginBlocksAgain(doc, [{ ...good, print: "two" }]);

    expect(mounts).toHaveLength(2);
    expect(mounts[0].stop).toHaveBeenCalledTimes(1);
  });

  it("puts the code back at the place the drawing stands now, words inside moved by the same amount", () => {
    const doc = pageDoc(placed("chart", "10-30", "12-28"));
    pluginBlocks(doc, [good]);
    const drawn = doc.querySelector("figure.plugin-block") as HTMLElement;
    drawn.setAttribute("data-at", "15-35");

    pluginBlocksAgain(doc, []);

    const back = doc.querySelector("figure.code") as HTMLElement;
    expect(back.getAttribute("data-at")).toBe("15-35");
    expect(back.querySelector("code")?.getAttribute("data-src")).toBe("17-33");
  });

  it("leaves a block it never lent as it stands", () => {
    const doc = pageDoc(`<figure class="plugin-block" data-at="1-2"></figure>${FENCE("rust")}`);

    expect(pluginBlocksAgain(doc, [])).toEqual([]);

    expect(doc.querySelectorAll("figure.plugin-block")).toHaveLength(1);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(1);
  });

  it("a mermaid fence no plugin claims stays as code", () => {
    const doc = pageDoc(FENCE("mermaid", "graph TD") + FENCE("mmd", "graph TD"));

    expect(pluginBlocksAgain(doc, [good])).toEqual([]);

    expect(doc.querySelectorAll("figure.code")).toHaveLength(2);
    expect(doc.querySelector("figure.plugin-block")).toBeNull();
  });

  it("draws mermaid and mmd with the plugin that claims both and gives both back when it goes", () => {
    const one = plugin("diagrams", ["ui.blocks"], "mermaid");
    const drawing: OpenPlugin = {
      ...one,
      contributes: {
        ...one.contributes,
        blocks: [...one.contributes.blocks, { ...one.contributes.blocks[0], language: "mmd" }],
      },
    };
    const doc = pageDoc(FENCE("mermaid", "a") + FENCE("mmd", "b"));

    expect(pluginBlocksAgain(doc, [drawing])).toHaveLength(2);
    expect(doc.querySelectorAll("figure.plugin-block")).toHaveLength(2);

    pluginBlocksAgain(doc, []);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(2);
    expect(doc.querySelector("figure.plugin-block")).toBeNull();
  });
});

describe("what a block tells Tisty it shows", () => {
  const PICTURE =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20" width="40" height="20" style="x:y"><rect width="9"/></svg>';
  const shown = () => mounts[0].wiring.methods["block.setDrawing"];
  const drawnOf = (doc: Document) => doc.querySelector("figure.plugin-block") as HTMLElement;

  const lookedAt = (drawn: Element) => decodeURIComponent((blockShot(drawn) ?? "").split(",")[1]);

  it("is a method of ui.blocks, and a block shows nothing before it says", () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);

    expect(shown().permission).toBe("ui.blocks");
    expect(blockShot(drawnOf(doc))).toBeNull();
    expect(drawnOf(doc).classList.contains("shows")).toBe(false);
    expect(drawnOf(doc).classList.contains("drawn")).toBe(false);
  });

  it("keeps a picture cleaned by Tisty, and marks the block as showing and drawn", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);

    expect(await shown().run({ svg: PICTURE })).toBeNull();

    const drawn = drawnOf(doc);
    expect(drawn.classList.contains("shows")).toBe(true);
    expect(drawn.classList.contains("drawn")).toBe(true);
    expect(blockShot(drawn)).toMatch(/^data:image\/svg\+xml;charset=utf-8,/);
    expect(lookedAt(drawn)).toContain("<rect");
    expect(lookedAt(drawn)).not.toContain("style=");
  });

  it("keeps the last picture it was told", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    await shown().run({ svg: PICTURE });

    await shown().run({ svg: PICTURE.replace("<rect", "<circle r='3'/><rect") });

    expect(lookedAt(drawnOf(doc))).toContain("<circle");
  });

  it("forgets it for null, but goes on showing: its words are read as code", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    await shown().run({ svg: PICTURE });

    await shown().run({ svg: null });

    expect(blockShot(drawnOf(doc))).toBeNull();
    expect(drawnOf(doc).classList.contains("shows")).toBe(true);
    expect(drawnOf(doc).classList.contains("drawn")).toBe(false);
  });

  it("is refused as invalid when what it says is no SVG, and Tisty keeps no picture of what is not one", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);

    for (const args of [
      undefined,
      null,
      {},
      { svg: undefined },
      { svg: 3 },
      { svg: "" },
      { svg: "<html/>" },
      { svg: "<svg" },
      { svg: '<svg xmlns="http://www.w3.org/2000/svg"/>' },
      { svg: `<!DOCTYPE svg [<!ENTITY a 'b'>]>${PICTURE}` },
      { svg: "x".repeat(900_001) },
    ]) {
      await shown().run({ svg: PICTURE });
      await expect(shown().run(args)).rejects.toMatchObject({ code: "invalid" });
      expect(blockShot(drawnOf(doc))).toBeNull();
      expect(drawnOf(doc).classList.contains("drawn")).toBe(false);
    }
  });

  it("shows again once a picture that is one follows a refused one", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    await expect(shown().run({ svg: "nope" })).rejects.toMatchObject({ code: "invalid" });

    await shown().run({ svg: PICTURE });

    expect(lookedAt(drawnOf(doc))).toContain("<rect");
    expect(drawnOf(doc).classList.contains("drawn")).toBe(true);
  });

  it("is kept for each block apart", async () => {
    const doc = pageDoc(FENCE("chart") + FENCE("chart", "b"));
    pluginBlocks(doc, [good]);

    await mounts[1].wiring.methods["block.setDrawing"].run({ svg: PICTURE });

    const [one, other] = Array.from(doc.querySelectorAll<HTMLElement>("figure.plugin-block"));
    expect(blockShot(one)).toBeNull();
    expect(blockShot(other)).not.toBeNull();
  });

  it("is null for an element that is no block of a plugin", () => {
    expect(blockShot(document.createElement("figure"))).toBeNull();
  });
});

describe("a block asking for what its presses open", () => {
  const pressing = () => mounts[0].wiring.methods["block.open"];
  class Pressed extends MouseEvent {
    constructor(type: string, init: MouseEventInit) {
      super(type, { ...init, view: null });
    }
  }
  const page = () => {
    document.body.innerHTML = FENCE("chart");
    vi.spyOn(document, "defaultView", "get").mockReturnValue({ MouseEvent: Pressed } as never);
    return document;
  };
  const figure = () => document.querySelector("figure.plugin-block") as HTMLElement;
  const press = () => mounts[0].wiring.onActed?.();
  const heard = () => {
    const events: [string, number][] = [];
    for (const name of ["click", "dblclick"])
      figure().addEventListener(name, (event) => events.push([name, (event as MouseEvent).detail]));
    return events;
  };
  const windowed: OpenPlugin = {
    ...good,
    contributes: {
      ...good.contributes,
      blocks: [{ ...good.contributes.blocks[0], window: "w.html" }],
    },
  };
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("is a method of ui.blocks", () => {
    pluginBlocks(page(), [good]);

    expect(pressing().permission).toBe("ui.blocks");
  });

  it("falls on the figure as a click with one, and answers nothing", async () => {
    const open = vi.fn();
    pluginBlocks(page(), [windowed], { open });
    press();
    const events = heard();

    expect(await pressing().run({ clicks: 1 })).toBeNull();

    expect(events).toEqual([["click", 1]]);
    expect(open).not.toHaveBeenCalled();
  });

  it("falls on it as a click and a double click with two", async () => {
    pluginBlocks(page(), [good]);
    press();
    const events = heard();

    await pressing().run({ clicks: 2 });

    expect(events).toEqual([
      ["click", 2],
      ["dblclick", 2],
    ]);
  });

  it("bubbles up to the page, as a press of the person does", async () => {
    pluginBlocks(page(), [good]);
    press();
    const onPage = vi.fn();
    document.body.addEventListener("click", onPage);

    await pressing().run({ clicks: 1 });

    expect(onPage).toHaveBeenCalledTimes(1);
    expect((onPage.mock.calls[0][0] as MouseEvent).target).toBe(figure());
    document.body.removeEventListener("click", onPage);
  });

  it("is refused as invalid for anything but one or two, before any other", async () => {
    const lent = pluginBlocks(page(), [good]);
    lent[0].drop();

    for (const args of [
      { clicks: 0 },
      { clicks: 3 },
      { clicks: "1" },
      { clicks: 1.5 },
      { clicks: null },
      { times: 1 },
      { clicks: 1, more: true },
      [],
      "1",
    ])
      await expect(pressing().run(args)).rejects.toMatchObject({ code: "invalid" });
  });

  it("is denied when the person has not just pressed something, with or without clicks", async () => {
    const open = vi.fn();
    pluginBlocks(page(), [windowed], { open });
    const events = heard();

    for (const args of [undefined, { clicks: 1 }, { clicks: 2 }])
      await expect(pressing().run(args)).rejects.toMatchObject({ code: "denied" });

    expect(events).toEqual([]);
    expect(open).not.toHaveBeenCalled();
  });

  it("is refused where no click or key was heard in its frame", async () => {
    pluginBlocks(page(), [good]);
    const events = heard();

    await expect(pressing().run({ clicks: 1 })).rejects.toMatchObject({ code: "denied" });

    expect(events).toEqual([]);
  });

  it("opens once for each gesture in that block, and never for one in another", async () => {
    document.body.innerHTML = FENCE("chart") + FENCE("chart", "b");
    const open = vi.fn();
    pluginBlocks(document, [windowed], { open });
    const run = (at: number) => mounts[at].wiring.methods["block.open"].run(undefined);

    mounts[1].wiring.onActed?.();
    await expect(run(0)).rejects.toMatchObject({ code: "denied" });
    expect(open).not.toHaveBeenCalled();
    await run(1);
    await expect(run(1)).rejects.toMatchObject({ code: "denied" });
    expect(open).toHaveBeenCalledTimes(1);
    mounts[1].wiring.onActed?.();
    await run(1);
    expect(open).toHaveBeenCalledTimes(2);
  });

  it("is stopped once the block is dropped, before asking about a press", async () => {
    const lent = pluginBlocks(page(), [good]);
    const events = heard();
    lent[0].drop();

    for (const pressed of [false, true]) {
      if (pressed) press();
      for (const args of [undefined, { clicks: 1 }])
        await expect(pressing().run(args)).rejects.toMatchObject({ code: "stopped" });
    }

    expect(events).toEqual([]);
  });

  it("is missing with no clicks and no window to open, however it is asked", async () => {
    pluginBlocks(page(), [good], { open: vi.fn() });
    press();
    const events = heard();

    for (const args of [undefined, null, {}])
      await expect(pressing().run(args)).rejects.toMatchObject({ code: "missing" });
    pluginBlocks(page(), [windowed]);

    await expect(mounts[1].wiring.methods["block.open"].run({})).rejects.toMatchObject({
      code: "missing",
    });
    expect(events).toEqual([]);
  });

  it("falls where the middle of the block is", async () => {
    pluginBlocks(page(), [good]);
    press();
    vi.spyOn(figure(), "getBoundingClientRect").mockReturnValue({
      left: 10,
      top: 20,
      width: 100,
      height: 40,
    } as DOMRect);
    let at: [number, number] = [0, 0];
    figure().addEventListener("click", (event) => {
      at = [(event as MouseEvent).clientX, (event as MouseEvent).clientY];
    });

    await pressing().run({ clicks: 1 });

    expect(at).toEqual([60, 40]);
  });
});

describe("the clicks of a block, as the page's own handlers take them", () => {
  const PICTURE = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"/>';
  const windowed: OpenPlugin = {
    ...good,
    contributes: {
      ...good.contributes,
      blocks: [{ ...good.contributes.blocks[0], window: "w.html" }],
    },
  };
  const wiredPage = async () => {
    const host = document.createElement("iframe");
    document.body.append(host);
    const doc = host.contentDocument as Document;
    doc.body.innerHTML = `<article class="page">${FENCE("chart")}</article>`;
    const open = vi.fn();
    const looked = vi.fn();
    pluginBlocks(doc, [windowed], { open });
    wired(doc, () => ({ body: "", onDoc: () => {}, onPicture: looked }));
    await mounts[0].wiring.methods["block.setDrawing"].run({ svg: PICTURE });
    return { open, looked, run: mounts[0].wiring.methods["block.open"].run };
  };
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("looks at its drawing large after one click", async () => {
    const { open, looked, run } = await wiredPage();

    mounts[0].wiring.onActed?.();
    await run({ clicks: 1 });
    vi.advanceTimersByTime(DOUBLE_MS);

    expect(looked).toHaveBeenCalledTimes(1);
    expect(open).not.toHaveBeenCalled();
  });

  it("opens its window after two, and does not look at it", async () => {
    const { open, looked, run } = await wiredPage();

    mounts[0].wiring.onActed?.();
    await run({ clicks: 2 });
    vi.advanceTimersByTime(DOUBLE_MS * 3);

    expect(open).toHaveBeenCalledExactlyOnceWith("charts", "chart", 3, 0, "a < b");
    expect(looked).not.toHaveBeenCalled();
  });
});

describe("the arguments a block on a page takes", () => {
  it("refuses one it does not know as invalid, and does nothing with the rest", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const { frame, wiring } = mounts[0];

    for (const [method, args] of [
      ["block.get", { id: 1 }],
      ["block.resize", { height: 100, width: 1 }],
      ["block.setDrawing", { svg: null, more: 1 }],
      ["block.open", { clicks: 1, more: 1 }],
    ] as const)
      for (const wrong of [args, [], "x", 3])
        await expect(wiring.methods[method].run(wrong)).rejects.toMatchObject({ code: "invalid" });

    expect(frame.style.height).toBe("40px");
    expect(doc.querySelector("figure.plugin-block")?.classList.contains("shows")).toBe(false);
  });

  it("takes none, null or an empty object where it asks for nothing", async () => {
    pluginBlocks(pageDoc(FENCE("chart")), [good]);

    for (const args of [undefined, null, {}])
      await expect(mounts[0].wiring.methods["block.get"].run(args)).resolves.toMatchObject({
        source: "a < b",
      });
  });
});

describe("what a page lends a block", () => {
  const withWindow = plugin("charts", ["ui.blocks"]);
  const windowed: OpenPlugin = {
    ...withWindow,
    contributes: {
      ...withWindow.contributes,
      blocks: [{ ...withWindow.contributes.blocks[0], window: "w.html" }],
    },
  };
  const drawnOf = (doc: Document) => doc.querySelector("figure.plugin-block") as HTMLElement;

  it("block.get says it opens only where the block has a window and the page lends an opener", async () => {
    const reads = async (doc: Document, plugins: OpenPlugin[], where?: object) => {
      const before = mounts.length;
      pluginBlocks(doc, plugins, where);
      return mounts[before].wiring.methods["block.get"].run(undefined);
    };
    expect(await reads(pageDoc(FENCE("chart")), [windowed], { open: vi.fn() })).toMatchObject({
      opens: true,
    });
    expect(await reads(pageDoc(FENCE("chart")), [windowed])).toMatchObject({ opens: false });
    expect(await reads(pageDoc(FENCE("chart")), [good], { open: vi.fn() })).toMatchObject({
      opens: false,
    });
  });

  it("lends the means to open its window to a block that has one, and one that lacks it has none", () => {
    const open = vi.fn();
    const doc = pageDoc(FENCE("chart", "a") + FENCE("chart", "b"));
    pluginBlocks(doc, [windowed], { open });
    const [first, second] = Array.from(doc.querySelectorAll<HTMLElement>("figure.plugin-block"));

    blockOpens(second)?.();

    expect(open).toHaveBeenCalledExactlyOnceWith("charts", "chart", 3, 1, "b");
    expect(blockOpens(first)).toBeTypeOf("function");
  });

  it("lends none without a window of the plugin or without a page to open it", () => {
    const one = pageDoc(FENCE("chart"));
    pluginBlocks(one, [good], { open: vi.fn() });
    const other = pageDoc(FENCE("chart"));
    pluginBlocks(other, [windowed]);
    const third = pageDoc(FENCE("chart"));
    pluginBlocks(third, [windowed], {});

    expect(blockOpens(drawnOf(one))).toBeUndefined();
    expect(blockOpens(drawnOf(other))).toBeUndefined();
    expect(blockOpens(drawnOf(third))).toBeUndefined();
    expect(blockOpens(document.createElement("figure"))).toBeUndefined();
  });

  it("opens with the words of the block as it was drawn", async () => {
    const open = vi.fn();
    const doc = pageDoc(FENCE("chart", "mine"));
    pluginBlocks(doc, [windowed], { open });

    blockOpens(drawnOf(doc))?.();

    expect(open).toHaveBeenCalledWith("charts", "chart", 3, 0, "mine");
  });

  it("is told the words being written in its place, within five seconds", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const call = mounts[0].bridge as unknown as { call: ReturnType<typeof vi.fn> };
    call.call.mockResolvedValue(null);

    blockChanged(drawnOf(doc), "new words");

    expect(call.call).toHaveBeenCalledExactlyOnceWith(
      "block.changed",
      { source: "new words" },
      5_000,
    );
  });

  it("is not troubled when the block does not answer, and nothing is told to a figure that is no block", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const call = mounts[0].bridge as unknown as { call: ReturnType<typeof vi.fn> };
    call.call.mockRejectedValue(new Error("timeout"));

    blockChanged(drawnOf(doc), "x");
    blockChanged(document.createElement("figure"), "x");
    await new Promise((done) => setTimeout(done));

    expect(call.call).toHaveBeenCalledTimes(1);
  });

  it("finds the blocks of a language, and no others, in the order of the page", () => {
    const doc = pageDoc(FENCE("chart", "a") + FENCE("other", "b") + FENCE("chart", "c"));
    pluginBlocks(doc, [good, { ...plugin("others", ["ui.blocks"], "other") }]);

    const alike = blocksAlike(doc, "chart");

    expect(alike.map((one) => blockSourceOf(one)?.source)).toEqual(["a", "c"]);
    expect(blocksAlike(doc, "other")).toHaveLength(1);
    expect(blocksAlike(doc, "none")).toEqual([]);
    expect(blocksAlike(doc, undefined)).toEqual([]);
  });
});

describe("the name of a file a block saves", () => {
  const two: OpenPlugin = {
    ...plugin("charts", ["ui.blocks"]),
    contributes: {
      commands: [],
      views: [],
      bars: [],
      blocks: [
        { language: "chart", title: "Chart", entry: "ui/block.html" },
        { language: "plot", title: "Plot", entry: "ui/block.html" },
      ],
    },
  };
  const saved = vi.mocked(pluginSave);
  const save = (at: number, name?: string) => {
    mounts[at].wiring.onActed?.();
    return mounts[at].wiring.methods["ui.save"].run({
      ...(name && { name }),
      kind: "txt",
      text: "x",
    });
  };
  beforeEach(() => {
    saved.mockClear();
  });

  it("is the document's, and which of the plugin's blocks it is, all its languages counted together", async () => {
    const doc = pageDoc(FENCE("chart") + FENCE("plot") + FENCE("rust") + FENCE("chart"));
    pluginBlocks(doc, [two], { title: () => "Doc" });

    await save(0);
    await save(1);
    await save(2);

    expect(saved.mock.calls.map(([, name]) => name)).toEqual(["Doc", "Doc-2", "Doc-3"]);
  });

  it("does not count the blocks of another plugin", async () => {
    const doc = pageDoc(FENCE("other") + FENCE("chart") + FENCE("chart"));
    pluginBlocks(doc, [good, plugin("others", ["ui.blocks"], "other")], { title: () => "Doc" });

    await save(1);
    await save(2);

    expect(saved.mock.calls.map(([, name]) => name)).toEqual(["Doc", "Doc-2"]);
  });

  it("is asked of the page as it stands when saving, not as it was drawn", async () => {
    let title = "First";
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good], { title: () => title });
    title = "Second";

    await save(0);

    expect(saved.mock.calls[0][1]).toBe("Second");
  });

  it("is counted as the blocks lie now, after one before it is gone", async () => {
    const doc = pageDoc(FENCE("chart", "a") + FENCE("chart", "b"));
    pluginBlocks(doc, [good], { title: () => "Doc" });
    doc.querySelector("figure.plugin-block")?.remove();

    await save(1);

    expect(saved.mock.calls[0][1]).toBe("Doc");
  });

  it("names the file the plugin names, and takes the untitled word for one with no name where the page gives no title", async () => {
    const named = pageDoc(FENCE("chart"));
    pluginBlocks(named, [good], { title: () => "Doc" });
    await save(0, "mine");
    expect(saved.mock.calls[0][1]).toBe("mine");

    pluginBlocks(pageDoc(FENCE("chart")), [good], { open: vi.fn() });
    await save(1);
    pluginBlocks(pageDoc(FENCE("chart")), [good]);
    await save(2);
    expect(saved.mock.calls.slice(1).map(([, name]) => name)).toEqual(["Untitled", "Untitled"]);
  });

  it("numbers the blocks of a page that lends no title after the untitled word", async () => {
    const doc = pageDoc(FENCE("chart", "a") + FENCE("chart", "b"));
    pluginBlocks(doc, [good]);

    await save(0);
    await save(1);

    expect(saved.mock.calls.map(([, name]) => name)).toEqual(["Untitled", "Untitled-2"]);
  });
});

describe("a block's frame telling what is lacking", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    forgetLacking();
    cleanup();
    vi.unstubAllGlobals();
  });

  it("counts the person as acting only right after a press, and no more once dropped", () => {
    let now = 5_000;
    vi.spyOn(performance, "now").mockImplementation(() => now);
    const [lent] = pluginBlocks(pageDoc(FENCE("chart")), [good]);
    const acting = () => (mounts[0].wiring as { acting?: () => boolean }).acting?.();
    const press = () => mounts[0].wiring.onActed?.();

    expect(acting()).toBe(false);
    press();
    expect(acting()).toBe(true);
    now += GESTURE_MS;
    expect(acting()).toBe(false);
    press();
    lent.drop();
    expect(acting()).toBe(false);
  });

  it("brings up the notice of a ui.save turned off right after a press, and not without one", async () => {
    const real = await vi.importActual<typeof import("../plugins/frame")>("../plugins/frame");
    vi.mocked(mountPlugin).mockImplementationOnce(real.mountPlugin);
    const ports: MessagePort[] = [];
    const Channel = MessageChannel;
    vi.stubGlobal(
      "MessageChannel",
      class extends Channel {
        constructor() {
          super();
          ports.push(this.port2);
        }
      },
    );
    document.body.innerHTML = FENCE("chart");
    const [lent] = pluginBlocks(document, [{ ...good, off: ["ui.save"] }]);
    const notice = renderHook(() => useLacking());
    const port = ports[0];
    const wiring = vi.mocked(mountPlugin).mock.lastCall?.[2];
    const saving = (id: number) =>
      new Promise((done) => {
        port.onmessage = (event) => {
          const said = JSON.parse(event.data);
          if (said.id === id) done(said);
        };
        const params = { name: "a", kind: "txt", text: "x" };
        port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, method: "ui.save", params }));
      });

    await act(async () => {
      expect(await saving(1)).toMatchObject({ error: { message: "denied" } });
    });
    expect(notice.result.current).toEqual([]);

    wiring?.onActed?.();
    await act(async () => {
      await saving(2);
    });
    expect(notice.result.current).toMatchObject([
      { plugin: "charts", method: "ui.save", option: "ui.save" },
    ]);
    lent.drop();
    port.close();
  });
});

describe("the words of a plugin's block", () => {
  const drawing = (inside: string) =>
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20">${inside}</svg>`;
  const blockOf = (source: string) => {
    const doc = pageDoc(FENCE("chart", source));
    pluginBlocks(doc, [good]);
    const drawn = doc.querySelector("figure.plugin-block") as HTMLElement;
    const run = (svg: string | null) => mounts[0].wiring.methods["block.setDrawing"].run({ svg });
    return { doc, drawn, run };
  };

  it("are those of its fence until it gives a drawing", () => {
    expect(blockWords(blockOf("uno dos").drawn)).toEqual(["uno dos"]);
  });

  it("are the labels of the last drawing it gave, in text and foreign parts", async () => {
    const { drawn, run } = blockOf("fuente");
    await run(drawing("<text>viejo</text>"));
    await run(
      drawing(
        '<text><tspan>Norte</tspan></text><foreignObject><div xmlns="http://www.w3.org/1999/xhtml">Sur &amp; 50%</div></foreignObject>',
      ),
    );
    expect(blockWords(drawn)).toEqual(["Norte", "Sur & 50%"]);
  });

  it("are told to the page each time it gives a drawing, even one refused or taken back", async () => {
    const { doc, drawn, run } = blockOf("uno");
    const heard = vi.fn();
    doc.addEventListener(BLOCK_DRAWN, heard);
    await run(drawing("<text>uno</text>"));
    await run(null);
    await expect(run("no")).rejects.toMatchObject({ code: "invalid" });
    expect(heard).toHaveBeenCalledTimes(3);
    expect(heard.mock.calls[0][0].target).toBe(drawn);
  });
});

describe("a document with more blocks than a page draws at once", () => {
  const many = (count: number, lang = "chart") =>
    Array.from({ length: count }, () => FENCE(lang)).join("");
  const left = (doc: Document) => doc.querySelectorAll("figure.code[data-too-many]");
  const drawn = (doc: Document) => doc.querySelectorAll("figure.plugin-block");

  it("frames fifty and leaves the rest as written, saying why", () => {
    const doc = pageDoc(many(MOST_LIVE + 3));

    expect(pluginBlocks(doc, [good])).toHaveLength(50);

    expect(mounts).toHaveLength(50);
    expect(drawn(doc)).toHaveLength(50);
    expect(left(doc)).toHaveLength(3);
    expect((left(doc)[0] as HTMLElement).dataset.tooMany).toBe(
      fill("pluginBlocksMany", "charts", "50"),
    );
  });

  it("frames no more when drawn again, and takes others in as some are taken away", () => {
    const doc = pageDoc(many(MOST_LIVE + 3));
    pluginBlocks(doc, [good]);

    expect(pluginBlocksAgain(doc, [good])).toEqual([]);
    expect(mounts).toHaveLength(50);
    expect(left(doc)).toHaveLength(3);

    for (const one of Array.from(drawn(doc)).slice(0, 2)) one.remove();

    expect(pluginBlocksAgain(doc, [good])).toHaveLength(2);
    expect(drawn(doc)).toHaveLength(50);
    expect(left(doc)).toHaveLength(1);
  });

  it("does not count the blocks that have a picture", () => {
    const bare = plugin("pictures", ["ui.blocks"], "pic");
    const pictured: OpenPlugin = {
      ...bare,
      contributes: {
        commands: [],
        views: [],
        bars: [],
        blocks: [{ language: "pic", title: "Pictured", entry: "b.html", picture: "p.html" }],
      },
    };
    const doc = pageDoc(many(60, "pic") + many(MOST_LIVE + 1));

    pluginBlocks(doc, [pictured, good]);
    pluginBlocksAgain(doc, [pictured, good]);

    expect(drawn(doc)).toHaveLength(60 + 50);
    expect(left(doc)).toHaveLength(1);
    expect(left(doc)[0].querySelector("code.language-chart")).not.toBeNull();

    doc.querySelector('figure.plugin-block[data-language="chart"]')?.remove();
    expect(pluginBlocksAgain(doc, [pictured, good])).toHaveLength(1);
    expect(left(doc)).toHaveLength(0);
    pluginBlocksAgain(doc, []);
  });

  it("drops what it said once the plugin is gone", () => {
    const doc = pageDoc(many(MOST_LIVE + 3));
    pluginBlocks(doc, [good]);

    pluginBlocksAgain(doc, []);

    expect(doc.querySelectorAll("[data-too-many]")).toHaveLength(0);
    expect(doc.querySelectorAll("figure.code")).toHaveLength(53);
  });
});
