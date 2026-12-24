import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const held = vi.hoisted(() => ({
  on: true,
  asked: [] as { name: string; html: string; lent?: string[] }[],
  answered: [] as unknown[],
  looks: undefined as undefined | (() => Promise<unknown>),
  blocks: [] as unknown[],
  inForce: undefined as undefined | (() => Promise<unknown[]>),
  went: [] as string[],
}));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  get PLUGINS() {
    return held.on;
  },
}));
vi.mock("../api/app", () => ({
  finishingAsked: () => Promise.resolve(held.asked),
  finishingAnswered: (answers: unknown) => {
    held.answered.push(answers);
    return Promise.resolve();
  },
}));
vi.mock("../api/plugins", () => ({
  pluginsInForce: () => (held.inForce ? held.inForce() : Promise.resolve([])),
  officialsWent: async () => held.went,
}));
vi.mock("../plugins/pictures", async (original) => ({
  ...(await original<typeof import("../plugins/pictures")>()),
  blockLooks: async (asked: unknown[]) => {
    held.blocks.push(asked);
    if (held.looks) return held.looks();
    return (block: { language: string }) =>
      block.language === "charts"
        ? {
            light:
              '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>day</text></svg>',
            dark: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>night</text></svg>',
          }
        : undefined;
  },
}));

import { finishWhatIsAsked } from "../finishing";

const charts = {
  id: "acme",
  name: "Charts",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "charts", title: "Chart", entry: "b.html", picture: "p.html" }],
  },
};
const official = { ...charts, lentEverywhere: true };

const fence = (language: string, source: string) =>
  `<figure class="code"><pre><code class="language-${language}">${source}</code></pre></figure>`;

type Answer = { name: string; html: string; notDrawn: number };

beforeEach(() => {
  held.on = true;
  held.asked = [];
  held.answered = [];
  held.blocks = [];
  held.looks = undefined;
  held.inForce = async () => [official];
});
afterEach(() => {
  document.body.innerHTML = "";
});

describe("finishing what is asked with what the plugins draw", () => {
  it("asks the plugins once for the fences of every page, and finishes each with both looks", async () => {
    held.asked = [
      { name: "a", html: fence("charts", "a=1") },
      { name: "b", html: fence("charts", "b=2") + fence("rust", "fn a() {}") },
    ];
    await finishWhatIsAsked();

    expect(held.blocks).toHaveLength(1);
    expect(held.blocks[0]).toEqual([
      { language: "charts", source: "a=1" },
      { language: "charts", source: "b=2" },
    ]);
    const [answers] = held.answered as [Answer[]];
    expect(answers.map((one) => one.name)).toEqual(["a", "b"]);
    expect(answers[0].html).toContain('<figure class="diagram">');
    expect(answers[0].html).toContain("day");
    expect(answers[0].html).toContain("night");
    expect(answers[1].html).toContain("language-rust");
    expect(answers.map((one) => one.notDrawn)).toEqual([0, 0]);
  });

  it("hands a community plugin only the pages Rust lends it, and shares the same words as code in the others", async () => {
    held.inForce = async () => [charts];
    held.asked = [
      { name: "a", html: fence("charts", "same"), lent: [] },
      { name: "b", html: fence("charts", "same"), lent: ["acme"] },
      { name: "c", html: fence("charts", "secret") },
    ];
    await finishWhatIsAsked();

    expect(held.blocks).toEqual([[{ language: "charts", source: "same" }]]);
    const [answers] = held.answered as [Answer[]];
    expect(answers.map((one) => one.html.includes("<svg"))).toEqual([false, true, false]);
    expect(answers[0].html).toContain("same");
    expect(answers.map((one) => one.notDrawn)).toEqual([0, 0, 0]);
  });

  it("asks for the width a page has on the web", async () => {
    held.asked = [{ name: "a", html: fence("charts", "a=1") }];
    const { blockLooks, WEB_ACROSS } = await import("../plugins/pictures");
    expect(WEB_ACROSS).toBe(740);
    expect(blockLooks).toBeTypeOf("function");
    await finishWhatIsAsked();
    expect(held.blocks).toHaveLength(1);
  });

  it("asks no plugin when no page holds a fence", async () => {
    held.asked = [{ name: "a", html: "<p>hola</p>" }];
    await finishWhatIsAsked();
    expect(held.blocks).toEqual([]);
    expect(held.answered).toEqual([[{ name: "a", html: "<p>hola</p>", notDrawn: 0 }]]);
  });

  it("asks no plugin with the flag off, and shares the code", async () => {
    held.on = false;
    held.asked = [{ name: "a", html: fence("charts", "a=1") }];
    await finishWhatIsAsked();
    expect(held.blocks).toEqual([]);
    const [answers] = held.answered as [Answer[]];
    expect(answers[0].html).toContain("a=1");
    expect(answers[0].html).not.toContain("<svg");
  });

  it("shares anyway as code when asking the plugins fails", async () => {
    held.asked = [{ name: "a", html: fence("charts", "a=1") }];
    held.looks = () => Promise.reject(new Error("plugin down"));
    await finishWhatIsAsked();
    const [answers] = held.answered as [Answer[]];
    expect(answers).toHaveLength(1);
    expect(answers[0].html).toContain("a=1");
    expect(answers[0].html).not.toContain("<svg");
    expect(answers[0].notDrawn).toBe(1);
  });

  it("shares anyway as code when the plugins in force cannot be read", async () => {
    held.asked = [{ name: "a", html: fence("charts", "a=1") }];
    held.inForce = () => Promise.reject(new Error("no"));
    await finishWhatIsAsked();
    const [answers] = held.answered as [Answer[]];
    expect(answers[0].html).toContain("a=1");
    expect(held.answered).toHaveLength(1);
  });

  it("counts a block whose plugin was asked and answered nothing, and leaves its code", async () => {
    held.asked = [{ name: "a", html: fence("charts", "a=1") }];
    held.looks = async () => () => null;
    await finishWhatIsAsked();
    const [answers] = held.answered as [Answer[]];
    expect(answers[0].notDrawn).toBe(1);
    expect(answers[0].html).toContain("a=1");
  });

  it("draws a shared diagram unless the person turned its plugin off or the plugins cannot be read", async () => {
    const asked = [
      {
        name: "a",
        html: '<figure class="diagram"><pre><code class="language-mermaid">gantt</code></pre></figure>',
      },
    ];
    const drawer = {
      ...official,
      contributes: {
        ...charts.contributes,
        blocks: [{ language: "mermaid", title: "Diagram", entry: "b.html", picture: "p.html" }],
      },
    };
    held.asked = asked;
    const look = (said: string) =>
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>${said}</text></svg>`;
    held.looks = async () => () => ({ light: look("day"), dark: look("night") });
    held.inForce = async () => [drawer];
    await finishWhatIsAsked();
    held.inForce = async () => [];
    await finishWhatIsAsked();
    held.went = ["diagrams"];
    await finishWhatIsAsked();
    held.went = [];
    held.inForce = () => Promise.reject(new Error("no"));
    await finishWhatIsAsked();

    const kinds = (held.answered as Answer[][]).map(
      ([one]) => /<figure class="(\w+)">/.exec(one.html)?.[1],
    );
    expect(kinds).toEqual(["diagram", "diagram", "code", "code"]);
  });

  it("answers null when what is asked cannot be read", async () => {
    held.asked = undefined as never;
    await finishWhatIsAsked();
    expect(held.answered).toEqual([null]);
  });
});
