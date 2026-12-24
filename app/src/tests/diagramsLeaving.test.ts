import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const held = vi.hoisted(() => ({
  html: "",
  asked: [] as string[],
  answers: true,
  inForce: [] as unknown[],
  went: [] as string[],
  answered: [] as { html: string; notDrawn: number }[][],
  native: vi.fn(),
}));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("mermaid", () => ({ default: { initialize: () => {}, render: held.native } }));
vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  docDrawn: async () => held.html,
}));
vi.mock("../api/app", () => ({
  finishingAsked: async () => [{ name: "a", html: held.html, lent: [] }],
  finishingAnswered: async (answers: (typeof held.answered)[number]) => {
    held.answered.push(answers);
  },
}));
vi.mock("../api/plugins", () => ({
  pluginsInForce: async () => held.inForce,
  officialsWent: async () => held.went,
}));
vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement) => {
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const call = async (_: string, { language, source }: { language: string; source: string }) => {
      held.asked.push(`${language}:${source}`);
      if (!held.answers) throw Object.assign(new Error("no"), { code: "failed" });
      return {
        svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>by the plugin</text></svg>`,
      };
    };
    return { frame, bridge: { stopped: false, stop: () => {}, call }, stop: () => {} };
  },
}));

import type { OpenPlugin } from "../api/pluginOpened";
import { finishWhatIsAsked } from "../finishing";
import { guideFiles } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { tellWent } from "../plugins/went";
import { webPage } from "../ui/webPage";
import { drawingsForWord } from "../ui/wordDrawings";

const block = (language: string) => ({
  language,
  title: "Diagram",
  entry: "block.html",
  picture: "picture.html",
});
const official = {
  id: "diagrams",
  name: "Diagramas",
  granted: ["ui.blocks"],
  lentEverywhere: true,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [block("mermaid"), block("mmd")],
  },
} as unknown as OpenPlugin;

const written = (language: string, source: string) =>
  `<figure class="diagram" data-at="0-9"><pre><code class="language-${language}">${source}</code></pre></figure>`;
const TWO = written("mermaid", "graph TD") + written("mmd", "pie");
const FENCES = ["mermaid:graph TD", "mmd:pie"];

const shot = async (svg: string) => (svg.includes("by the plugin") ? "png" : null);
const draw = vi.fn(async () => "<svg/>");

type Left = { readonly drawn: number; readonly notDrawn: number };

const onPage = (html: string) =>
  new DOMParser().parseFromString(html, "text/html").querySelectorAll("figure.plugin-block > img")
    .length;

const ways: Record<string, () => Promise<Left>> = {
  "a page on the web": async () => {
    const { html, notDrawn } = await webPage(["x"], "x");
    return { drawn: onPage(html), notDrawn };
  },
  "a PDF": async () => {
    const { html, notDrawn } = await webPage(["x"], "x", { leaf: "a4" });
    return { drawn: onPage(html), notDrawn };
  },
  Word: async () => {
    const { drawings, notDrawn } = await drawingsForWord(["x"], { draw, shot });
    return { drawn: drawings.length, notDrawn };
  },
  Folio: async () => {
    await finishWhatIsAsked();
    const [{ html, notDrawn }] = held.answered[0];
    return { drawn: html.split('data-theme="light"').length - 1, notDrawn };
  },
};

const installed = (plugins: readonly OpenPlugin[], went: string[] = []) => {
  setOpen([...plugins]);
  held.inForce = [...plugins];
  held.went = went;
  tellWent(went as never);
};

beforeEach(() => {
  held.html = TWO;
  held.asked = [];
  held.answers = true;
  held.answered = [];
  held.native.mockReset();
  draw.mockClear();
});
afterEach(() => {
  installed([]);
  setOpen(null);
  guideFiles([]);
  document.body.innerHTML = "";
});

describe.each(Object.entries(ways))("the diagrams of %s", (_, leaves) => {
  it("are drawn by their plugin, never by Tisty", async () => {
    installed([official]);

    expect(await leaves()).toEqual({ drawn: 2, notDrawn: 0 });

    expect(new Set(held.asked)).toEqual(new Set(FENCES));
    expect(held.native).not.toHaveBeenCalled();
    expect(draw).not.toHaveBeenCalled();
  });

  it("go as code, and are counted, where their plugin cannot draw them", async () => {
    installed([official]);
    held.answers = false;

    expect(await leaves()).toEqual({ drawn: 0, notDrawn: 2 });
    expect(held.native).not.toHaveBeenCalled();
  });

  it("go as code with nothing to say once the person turned the plugin off", async () => {
    installed([], ["diagrams"]);

    expect(await leaves()).toEqual({ drawn: 0, notDrawn: 0 });
    expect(held.asked).toEqual([]);
  });
});
