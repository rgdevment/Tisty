import { asCode, diagrams, finished } from "tisty-editor/read";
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

vi.mock("../featureFlags", async (whole) => ({
  ...(await whole<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));

import { holdsPluginBlock, pluginBlocks, pluginBlocksAgain } from "../plugins/blocks";
import { guideFiles } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { tellWent } from "../plugins/went";
import { type Reaching, worn } from "../ui/dressing";
import { drawingsForWord } from "../ui/wordDrawings";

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
  tellWent([]);
  setOpen(null);
  guideFiles([]);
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

  it("of Tisty's own guide is drawn by the engine alone, with no button on it", async () => {
    const page = pageWith(TWO);
    expect(pluginBlocks(page, [])).toEqual([]);
    await drawnByTisty();

    expect(figures()).toEqual(DRAWN);
    expect(document.querySelector("button, iframe")).toBeNull();
  });

  it("of Tisty's own guide goes back to Tisty when the plugin is closed, and to the plugin when it opens again", async () => {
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

  const asWritten = () =>
    Array.from(document.querySelectorAll("figure"), (one) => ({
      kind: one.className,
      at: one.getAttribute("data-at"),
      fence: one.querySelector("pre > code")?.className ?? null,
      says: one.querySelector("pre > code")?.textContent ?? null,
    }));
  const CODE = [
    { kind: "code", at: "0-30", fence: "language-mermaid", says: "gantt" },
    { kind: "code", at: "32-60", fence: "language-mmd", says: "pie title Gastos" },
  ];
  const settled = () => new Promise((done) => setTimeout(done, 50));

  it("reads as a code block once the person turned the plugin off, with nothing of what it says changed", async () => {
    tellWent(["diagrams"]);
    setOpen([]);
    worn(pageWith(TWO), () => true);
    await settled();

    expect(asWritten()).toEqual(CODE);
    expect(document.querySelector("svg")).toBeNull();
  });

  it("offers the language of that code block, as of any other", async () => {
    tellWent(["diagrams"]);
    setOpen([]);
    worn(pageWith(TWO), () => true, { onLanguage: () => {} } as unknown as Reaching);
    await settled();

    expect(Array.from(document.querySelectorAll(".code-lang"), (one) => one.textContent)).toEqual([
      "mermaid",
      "mmd",
    ]);
  });

  it("waits as code while the plugins are still on their way", async () => {
    const page = pageWith(TWO);
    worn(page, () => true);
    await settled();
    expect(asWritten()).toEqual(CODE);

    setOpen([official]);
    expect(pluginBlocksAgain(page, [official])).toHaveLength(2);
    expect(document.querySelector("svg")).toBeNull();
    expect(await read(0)).toMatchObject({ source: "gantt" });
  });

  it("goes back to code when the plugin is turned off, and to the plugin when it is on again", async () => {
    setOpen([official]);
    const page = pageWith(TWO);
    expect(pluginBlocks(page, [official])).toHaveLength(2);

    setOpen([]);
    expect(pluginBlocksAgain(page, [])).toEqual([]);
    asCode(page);
    expect(asWritten()).toEqual(CODE);

    setOpen([official]);
    expect(pluginBlocksAgain(page, [official])).toHaveLength(2);
    expect(await read(mounts.length - 2)).toMatchObject({ language: "mermaid", source: "gantt" });
    expect(await read(mounts.length - 1)).toMatchObject({
      language: "mmd",
      source: "pie title Gastos",
    });
    expect(document.querySelector("svg")).toBeNull();
  });

  it("stays drawn in what Tisty wrote itself", async () => {
    setOpen([]);
    guideFiles(["guide.md"]);
    worn(pageWith(TWO), () => true, { file: "guide.md" } as Reaching);

    await vi.waitFor(() => expect(document.querySelectorAll("figure.drawn")).toHaveLength(2));
  });

  it("travels as code when it is shared with the plugin turned off", async () => {
    tellWent(["diagrams"]);
    setOpen([]);
    const draw = vi.fn();

    const { html, notDrawn } = await finished(TWO, draw, undefined, true);

    expect(draw).not.toHaveBeenCalled();
    expect(notDrawn).toBe(0);
    const page = new DOMParser().parseFromString(html, "text/html");
    expect(
      Array.from(page.querySelectorAll("figure.code pre > code"), (one) => one.textContent),
    ).toEqual(["gantt", "pie title Gastos"]);
    expect(page.querySelector("figure.diagram, svg, [class*='language-']")).toBeNull();
  });

  it("goes into Word as code once the plugin was turned off, with no picture of it", async () => {
    tellWent(["diagrams"]);
    setOpen([]);
    const draw = vi.fn();

    const drawings = await drawingsForWord(["x"], {
      drawn: async () => TWO,
      draw,
      pictures: undefined,
    });

    expect(draw).not.toHaveBeenCalled();
    expect(drawings).toEqual({ drawings: [], notDrawn: 0 });
  });

  it("is its own words, never an empty box, where its plugin stopped or cannot run", async () => {
    setOpen([]);
    worn(pageWith(TWO), () => true);
    await settled();

    expect(asWritten()).toEqual(CODE);
    expect(document.querySelector("svg")).toBeNull();
  });

  it("counts as not drawn in Word where its plugin stopped or cannot run", async () => {
    setOpen([]);
    const draw = vi.fn();

    const drawings = await drawingsForWord(["x"], {
      drawn: async () => TWO,
      draw,
      pictures: undefined,
    });

    expect(draw).not.toHaveBeenCalled();
    expect(drawings).toEqual({ drawings: [], notDrawn: 2 });
  });
});
