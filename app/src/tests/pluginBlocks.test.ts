import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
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
      (into: HTMLElement, plugin: { id: string; entry?: string }, wiring: never, look: unknown) => {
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

import {
  blockSourceOf,
  holdsPluginBlock,
  languageOf,
  pluginBlocks,
  pluginBlocksAgain,
} from "../plugins/blocks";
import { BridgeRefusal, type Grants, type Methods, openBridge } from "../plugins/bridge";
import { setOpener } from "../plugins/opening";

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
    expect(mounts[0].frame.title).toBe("Title charts");
    expect(mounts[0].frame.style.height).toBe("40px");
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

  it("block.read answers language and source, only with its permission", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const m = mounts[0].wiring.methods["block.read"];
    expect(m.permission).toBe("ui.blocks");
    expect(await m.run(undefined)).toEqual({ language: "chart", source: "a < b" });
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
  it("block.read gives its own fence's text alone, without docs.read, and nothing of the rest of the document", async () => {
    const doc = pageDoc(
      `<h1 data-at="0-2">Secret title</h1><p data-at="2-3">Private words</p>${FENCE("chart", "mine")}${FENCE("chart", "other")}`,
    );
    const { pluginCall } = await import("../api/plugins");
    vi.mocked(pluginCall).mockClear();
    pluginBlocks(doc, [good]);
    expect(good.granted).not.toContain("docs.read");
    const answer = await mounts[0].wiring.methods["block.read"].run(undefined);
    expect(answer).toStrictEqual({ language: "chart", source: "mine" });
    const said = JSON.stringify(answer);
    for (const kept of ["Secret title", "Private words", "other", "3-20"])
      expect(said).not.toContain(kept);
    expect(pluginCall).not.toHaveBeenCalled();
    expect(await mounts[1].wiring.methods["block.read"].run(undefined)).toStrictEqual({
      language: "chart",
      source: "other",
    });
  });

  it("block.size clamps and refuses invalid", async () => {
    const doc = pageDoc(FENCE("chart"));
    pluginBlocks(doc, [good]);
    const { frame, wiring } = mounts[0];
    const size = wiring.methods["block.size"];
    expect(size.permission).toBe("ui.blocks");
    await size.run({ height: 100.2 });
    expect(frame.style.height).toBe("101px");
    await size.run({ height: 5 });
    expect(frame.style.height).toBe("40px");
    await size.run({ height: 99999 });
    expect(frame.style.height).toBe("2400px");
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

  it("block.size ignores a fourth climb within 250 ms but always allows shrinking", async () => {
    vi.useFakeTimers();
    try {
      const doc = pageDoc(FENCE("chart"));
      pluginBlocks(doc, [good]);
      const { frame, wiring } = mounts[0];
      const size = wiring.methods["block.size"];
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

  it("ui.open works until dropped, then is refused silently", async () => {
    const opened = vi.fn();
    setOpener(() => ({ read: ["docs.get", "d1"], open: opened }));
    const doc = pageDoc(FENCE("chart") + FENCE("chart"));
    const lent = pluginBlocks(doc, [good]);
    const open = (at: number) => mounts[at].wiring.methods["ui.open"].run({ doc: "d1" });
    await open(0);
    expect(opened).toHaveBeenCalledTimes(1);
    lent[1].drop();
    await open(1);
    expect(opened).toHaveBeenCalledTimes(1);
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
