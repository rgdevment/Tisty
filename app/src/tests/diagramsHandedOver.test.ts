import { diagrams } from "tisty-editor/read";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("mermaid", () => ({
  default: {
    initialize: () => {},
    render: async (_: string, source: string) => ({
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><text>${source}</text></svg>`,
    }),
  },
}));
const mounts = vi.hoisted(
  () => [] as { methods: Record<string, { run: (args?: unknown) => unknown }> }[],
);
vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement, _: unknown, wiring: (typeof mounts)[number]) => {
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    mounts.push(wiring);
    return { frame, bridge: { stopped: false, stop: () => {}, call: async () => null }, stop() {} };
  },
}));

const side = vi.hoisted(() => ({ handed: true }));
vi.mock("../plugins/handed", async (whole) => {
  const real = await whole<typeof import("../plugins/handed")>();
  const { pluginsComing } = await import("../plugins/host");
  return { ...real, diagramsWait: () => side.handed && pluginsComing() };
});

import { holdsPluginBlock, pluginBlocks, pluginBlocksAgain } from "../plugins/blocks";
import { awaitPlugins, setOpen } from "../plugins/host";
import { worn } from "../ui/dressing";

const block = (language: string) => ({ language, title: "Diagrama", entry: "b.html" });
const official = {
  id: "diagrams",
  name: "Diagramas",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [block("mermaid"), block("mmd")],
  },
} as unknown as OpenPlugin;

const fence = (language: string, source: string, at: string) =>
  `<figure class="diagram" data-at="${at}"><pre><code class="language-${language}">${source}</code></pre></figure>`;
const pageWith = (html: string) => {
  document.body.innerHTML = `<div class="page">${html}</div>`;
  return document;
};
const drawnByTisty = () => diagrams(document, false, () => true);
const figures = () =>
  Array.from(document.querySelectorAll("figure"), (one) => ({
    kind: one.className,
    at: one.getAttribute("data-at"),
    says: one.querySelector("svg text")?.textContent ?? null,
  }));

const TWO = fence("mermaid", "gantt", "0-30") + fence("mmd", "pie title Gastos", "32-60");
const DRAWN = [
  { kind: "diagram drawn", at: "0-30", says: "gantt" },
  { kind: "diagram drawn", at: "32-60", says: "pie title Gastos" },
];
const read = (nth: number) => mounts[nth].methods["block.get"].run();

beforeEach(() => {
  mounts.length = 0;
});
afterEach(() => {
  setOpen(null);
  side.handed = true;
  document.body.innerHTML = "";
});

describe("a diagram of the page and the plugin of diagrams", () => {
  it("is taken by the plugin, which gets its words and the name its fence goes by", async () => {
    const page = pageWith(TWO);
    expect(holdsPluginBlock(document.querySelector("figure") as Element, [official])).toBe(true);
    expect(pluginBlocks(page, [official])).toHaveLength(2);
    await drawnByTisty();

    expect(figures().map(({ kind, at }) => [kind, at])).toEqual([
      ["plugin-block", "0-30"],
      ["plugin-block", "32-60"],
    ]);
    expect(await read(0)).toMatchObject({ language: "mermaid", source: "gantt" });
    expect(await read(1)).toMatchObject({ language: "mmd", source: "pie title Gastos" });
  });

  it("is only drawn by Tisty with no plugin, with no button on it", async () => {
    const page = pageWith(TWO);
    expect(pluginBlocks(page, [])).toEqual([]);
    await drawnByTisty();

    expect(figures()).toEqual(DRAWN);
    expect(document.querySelector("button, iframe")).toBeNull();
  });

  it("goes back to Tisty when the plugin is closed, and to the plugin when it opens again", async () => {
    const page = pageWith(TWO);
    pluginBlocks(page, [official]);
    expect(pluginBlocksAgain(page, [])).toEqual([]);
    await drawnByTisty();
    expect(figures()).toEqual(DRAWN);

    expect(pluginBlocksAgain(page, [official])).toHaveLength(2);
    await drawnByTisty();
    expect(figures().map(({ kind }) => kind)).toEqual(["plugin-block", "plugin-block"]);
    expect(await read(2)).toMatchObject({ language: "mermaid", source: "gantt" });
    expect(await read(3)).toMatchObject({ language: "mmd", source: "pie title Gastos" });
  });

  it("is taken from Tisty by a plugin that opens once it is drawn, or while it is being drawn", async () => {
    const page = pageWith(TWO);
    pluginBlocks(page, []);
    const drawing = drawnByTisty();
    expect(pluginBlocksAgain(page, [official])).toHaveLength(2);
    await drawing;
    expect(figures().map(({ kind }) => kind)).toEqual(["plugin-block", "plugin-block"]);
    expect(document.querySelector("svg")).toBeNull();
  });

  it("stays drawn when a plugin of another fence opens", async () => {
    const page = pageWith(TWO);
    pluginBlocks(page, []);
    await drawnByTisty();
    const other = {
      ...official,
      contributes: { ...official.contributes, blocks: [block("chart")] },
    } as OpenPlugin;

    expect(pluginBlocksAgain(page, [other])).toEqual([]);
    expect(figures()).toEqual(DRAWN);
  });

  const dressed = async () => {
    worn(pageWith(TWO), () => true);
    await vi.waitFor(() => expect(document.querySelectorAll("figure.drawn")).toHaveLength(2));
  };

  it("waits, before the window hears which plugins are open, for whoever is to draw it", async () => {
    awaitPlugins();
    const page = pageWith(TWO);
    worn(page, () => true);
    await new Promise((done) => setTimeout(done, 50));
    expect(figures().map(({ says }) => says)).toEqual([null, null]);

    setOpen([official]);
    expect(pluginBlocksAgain(page, [official])).toHaveLength(2);
    expect(await read(0)).toMatchObject({ source: "gantt" });
  });

  it("waits for nobody in a window that brings no plugins, nor while Tisty keeps its diagrams", async () => {
    await dressed();
    awaitPlugins();
    side.handed = false;
    await dressed();
  });
});
