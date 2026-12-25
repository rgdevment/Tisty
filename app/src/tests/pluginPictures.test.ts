import type { BlockDrawArgs } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { BridgeRefusal } from "../plugins/bridge";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn().mockResolvedValue({}) }));

type Answer = (asked: BlockDrawArgs, within: number) => Promise<unknown>;
const mounts: {
  into: HTMLElement;
  plugin: { id: string; entry?: string };
  look: HTMLElement;
  stop: ReturnType<typeof vi.fn>;
  asked: BlockDrawArgs[];
  methods: Record<string, { permission: string }>;
}[] = [];
const answers: Record<string, Answer> = {};

vi.mock("../plugins/frame", () => ({
  mountPlugin: (
    into: HTMLElement,
    plugin: { id: string; entry?: string },
    wiring: { methods: Record<string, { permission: string }> },
    look: HTMLElement,
  ) => {
    if (!answers[plugin.id]) throw new Error("not a plugin id");
    const frame = document.createElement("iframe");
    into.append(frame);
    const stop = vi.fn();
    const asked: BlockDrawArgs[] = [];
    mounts.push({ into, plugin, look, stop, asked, methods: wiring.methods });
    const call = (method: string, about: BlockDrawArgs, within: number) => {
      expect(method).toBe("block.draw");
      asked.push(about);
      return answers[plugin.id](about, within);
    };
    return { frame, bridge: { call, stop, stopped: false }, stop };
  },
}));

import { blockLooks, blockPictures, pictured, pictureKey } from "../plugins/pictures";

const plugin = (id: string, picture?: string, granted = ["ui.blocks"]): OpenPlugin => ({
  id,
  name: id,
  granted,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [
      { language: id, title: `Title ${id}`, entry: "block.html", ...(picture ? { picture } : {}) },
    ],
  },
});

const svg = (inside = "", said = 'viewBox="0 0 100 50"') =>
  `<svg xmlns="http://www.w3.org/2000/svg" ${said}>${inside}</svg>`;

beforeEach(() => {
  mounts.length = 0;
  for (const id of Object.keys(answers)) delete answers[id];
});
afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = "";
});

describe("the blocks a plugin draws for where no page runs", () => {
  it("asks each distinct block once, in one unseen frame that is taken out after", async () => {
    answers.charts = async ({ source }) => ({ svg: svg(`<text>${source}</text>`) });
    const asking = blockPictures(
      [
        { language: "charts", source: "a" },
        { language: "charts", source: "b" },
        { language: "charts", source: "a" },
        { language: "rust", source: "fn" },
      ],
      640.4,
      [plugin("charts", "picture.html")],
    );
    const room = mounts[0].into;
    expect(room.isConnected).toBe(true);
    expect(room.inert).toBe(true);
    expect(room.style.opacity).toBe("0");
    expect(room.style.fontSize).toBe("15px");
    expect(mounts[0].look).toBe(room);
    const found = await asking;

    expect(mounts).toHaveLength(1);
    expect(mounts[0].plugin).toEqual({
      id: "charts",
      page: "block-picture",
      entry: "picture.html",
    });
    expect(mounts[0].asked).toEqual([
      { language: "charts", source: "a", width: 640, dark: false },
      { language: "charts", source: "b", width: 640, dark: false },
    ]);
    expect([...found.keys()]).toEqual(["charts\na", "charts\nb"]);
    expect(found.get(pictureKey({ language: "charts", source: "a" }))?.title).toBe("Title charts");
    expect(mounts[0].stop).toHaveBeenCalled();
    expect(room.isConnected).toBe(false);
  });

  it("lets the picture page call linked.check under the linked permission held", async () => {
    answers.charts = async () => ({ svg: svg() });
    await blockPictures([{ language: "charts", source: "a" }], 600, [
      plugin("charts", "p.html", ["ui.blocks", "linked.resolve"]),
    ]);

    expect(mounts[0].methods["linked.check"]?.permission).toBe("linked.resolve");
  });

  it("mounts nothing for a plugin with no picture page, without its blocks granted, or with no words", async () => {
    answers.charts = async () => ({ svg: svg() });
    const asked = [{ language: "charts", source: "a" }];
    expect((await blockPictures(asked, 600, [plugin("charts")])).size).toBe(0);
    expect((await blockPictures(asked, 600, [plugin("charts", "p.html", [])])).size).toBe(0);
    const empty = [{ language: "charts", source: " \n" }];
    expect((await blockPictures(empty, 600, [plugin("charts", "p.html")])).size).toBe(0);
    expect(mounts).toHaveLength(0);
  });

  it("goes on past a block its page refuses, and stops at the first one it is silent on", async () => {
    answers.charts = async ({ source }) => {
      if (source === "no") throw new BridgeRefusal("failed");
      if (source === "late") throw new BridgeRefusal("timeout");
      return { svg: svg() };
    };
    const found = await blockPictures(
      ["no", "yes", "late", "after"].map((source) => ({ language: "charts", source })),
      600,
      [plugin("charts", "p.html")],
    );
    expect([...found.keys()]).toEqual(["charts\nyes"]);
    expect(mounts[0].asked.map((one) => one.source)).toEqual(["no", "yes", "late"]);
    expect(mounts[0].into.isConnected).toBe(false);
  });

  it("gives a plugin no more than its whole time, however many blocks it has", async () => {
    vi.useFakeTimers({ toFake: ["Date"], now: 0 });
    const waits: number[] = [];
    answers.charts = async (_, within) => {
      waits.push(within);
      vi.setSystemTime(Date.now() + 7_000);
      return { svg: svg() };
    };
    const found = await blockPictures(
      ["a", "b", "c", "d"].map((source) => ({ language: "charts", source })),
      600,
      [plugin("charts", "p.html")],
    );
    expect(waits).toEqual([8_000, 8_000, 8_000, 3_000]);
    expect(found.size).toBe(4);
  });

  it("leaves one plugin's trouble out of another's drawings", async () => {
    answers.maps = async () => ({ svg: svg() });
    const found = await blockPictures(
      [
        { language: "charts", source: "a" },
        { language: "maps", source: "a" },
      ],
      600,
      [plugin("charts", "p.html"), plugin("maps", "p.html")],
    );
    expect([...found.keys()]).toEqual(["maps\na"]);
    expect(document.body.children).toHaveLength(0);
  });
});

describe("the width a plugin gives its drawing", () => {
  const found = async (said: Record<string, unknown>) => {
    answers.charts = async () => ({ svg: svg(), ...said });
    const all = await blockPictures([{ language: "charts", source: "a" }], 600, [
      plugin("charts", "p.html"),
    ]);
    return all.get(pictureKey({ language: "charts", source: "a" }));
  };

  it("keeps the letters and whether it is seen whole", async () => {
    expect(await found({ letters: 24.5, whole: true })).toMatchObject({
      letters: 24.5,
      whole: true,
    });
    expect(await found({ letters: 2_000 })).toMatchObject({ letters: 2_000, whole: false });
  });

  it("drops letters that are not a width a page could hold, and the whole that goes with them", async () => {
    for (const letters of ["12", null, 0, -3, Number.NaN, Number.POSITIVE_INFINITY, 2_001]) {
      const picture = await found({ letters, whole: true });
      expect(picture?.svg).toBeTruthy();
      expect(picture).not.toHaveProperty("letters");
      expect(picture).not.toHaveProperty("whole");
    }
  });

  it("holds one so tall for its width that it would run over sheet after sheet to one", async () => {
    const of = (box: string) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}"/>`;
    expect(await found({ svg: of("0 0 340 9636"), letters: 22 })).toMatchObject({ letters: 22 });
    expect(await found({ svg: of("0 0 10 1000"), letters: 22 })).toMatchObject({ letters: 22 });
    for (const box of ["0 0 10 1001", "0 0 1 100000"]) {
      const picture = await found({ svg: of(box), letters: 22, whole: true });
      expect(picture?.svg).toBeTruthy();
      expect(picture).not.toHaveProperty("letters");
      expect(picture).not.toHaveProperty("whole");
    }
  });

  it("takes whole only when it is true", async () => {
    for (const whole of [1, "true", {}, false, undefined])
      expect((await found({ letters: 10, whole }))?.whole).toBe(false);
  });

  it("says neither when the plugin says nothing", async () => {
    const picture = await found({});
    expect(picture).not.toHaveProperty("letters");
    expect(picture).not.toHaveProperty("whole");
  });
});

describe("the two looks of a block", () => {
  const block = (source: string) => ({ language: "charts", source });

  it("tells the plugin which look it asks, and paints the dark room dark without light colours", async () => {
    answers.charts = async () => ({ svg: svg() });
    const rooms: { theme: string | undefined; css: string }[] = [];
    const asking = [false, true].map((dark) =>
      blockPictures([block("a")], 600, [plugin("charts", "p.html")], dark),
    );
    for (const { look } of mounts)
      rooms.push({ theme: look.dataset.theme, css: look.style.cssText });
    await Promise.all(asking);

    expect(mounts.map((one) => one.asked[0].dark)).toEqual([false, true]);
    expect(rooms[0].theme).toBeUndefined();
    expect(rooms[1].theme).toBe("dark");
    expect(rooms[1].css).not.toContain("--tisty-");
    expect(rooms[1].css).toContain("opacity: 0");
  });

  it("asks the light look unless told dark", async () => {
    answers.charts = async () => ({ svg: svg() });
    await blockPictures([block("a")], 600, [plugin("charts", "p.html")]);
    expect(mounts[0].asked[0].dark).toBe(false);
  });

  it("answers per block with both looks, each from its own call", async () => {
    answers.charts = async ({ source, dark }) => ({
      svg: svg(`<text>${source}${dark ? "-dark" : "-light"}</text>`),
    });
    const looks = await blockLooks([block("a"), block("b")], 740, [plugin("charts", "p.html")]);

    expect(mounts).toHaveLength(2);
    const a = looks(block("a"));
    expect(a?.light).toContain("a-light");
    expect(a?.dark).toContain("a-dark");
    expect(looks(block("b"))?.dark).toContain("b-dark");
    expect(document.body.children).toHaveLength(0);
  });

  it("asks both looks at once, so a silent plugin holds no longer than for one", async () => {
    vi.useFakeTimers({ toFake: ["Date"], now: 0 });
    answers.charts = async (_, within) => {
      vi.setSystemTime(Date.now() + within);
      throw new BridgeRefusal("timeout");
    };
    const asking = blockLooks([block("a")], 740, [plugin("charts", "p.html")]);
    expect(mounts).toHaveLength(2);
    const looks = await asking;
    expect(looks(block("a"))).toBeNull();
  });

  it("answers null for a block whose plugin was asked and gave one look only", async () => {
    answers.charts = async ({ dark }) => {
      if (dark) throw new BridgeRefusal("failed");
      return { svg: svg() };
    };
    const looks = await blockLooks([block("a")], 740, [plugin("charts", "p.html")]);
    expect(looks(block("a"))).toBeNull();
  });

  it("answers null when the plugin gives a drawing that is not one", async () => {
    answers.charts = async () => ({ svg: "<p>no</p>" });
    const looks = await blockLooks([block("a")], 740, [plugin("charts", "p.html")]);
    expect(looks(block("a"))).toBeNull();
  });

  it("answers undefined for a language no plugin here draws, a plugin with no picture page, and no words", async () => {
    answers.charts = async () => ({ svg: svg() });
    const open = [plugin("charts", "p.html"), plugin("maps")];
    const looks = await blockLooks(
      [{ language: "rust", source: "fn" }, { language: "maps", source: "m" }, block(" \n")],
      740,
      open,
    );
    expect(looks({ language: "rust", source: "fn" })).toBeUndefined();
    expect(looks({ language: "unknown", source: "x" })).toBeUndefined();
    expect(looks(block(" \n"))).toBeUndefined();
    expect(looks({ language: "maps", source: "m" })).toBeUndefined();
  });

  it("asks nothing and answers undefined for everything when no plugin is open", async () => {
    const looks = await blockLooks([block("a")], 740, []);
    expect(mounts).toHaveLength(0);
    expect(looks(block("a"))).toBeUndefined();
  });
});

const rootOf = (said: string | null) =>
  new DOMParser().parseFromString(said ?? "", "image/svg+xml").documentElement;

describe("what a plugin answers as its drawing", () => {
  it("takes its size from the viewBox or from pixels, and drops the root's style", () => {
    const boxed = rootOf(
      pictured({ svg: svg("", 'viewBox="0,0,120,45" width="100%" style="width:9px"') }),
    );
    expect([boxed.getAttribute("width"), boxed.getAttribute("height")]).toEqual(["120", "45"]);
    expect(boxed.hasAttribute("style")).toBe(false);
    const plain = rootOf(pictured({ svg: svg("", 'width="80px" height="40"') }));
    expect(plain.getAttribute("viewBox")).toBe("0 0 80 40");
  });

  it("keeps a huge one within bounds, whole", () => {
    const big = rootOf(pictured({ svg: svg("", 'viewBox="0 0 40000 10000"') }));
    expect([big.getAttribute("width"), big.getAttribute("height")]).toEqual(["2000", "500"]);
    expect(big.getAttribute("viewBox")).toBe("0 0 40000 10000");
  });

  it("refuses what is not one well-formed SVG of a known size", () => {
    for (const said of [
      null,
      "x",
      {},
      { svg: 3 },
      { svg: "" },
      { svg: "<p>hola</p>" },
      { svg: "<svg viewBox='0 0 1 1'/>" },
      { svg: svg("<g>") },
      { svg: svg("", "") },
      { svg: svg("", 'viewBox="0 0 0 10"') },
      { svg: svg("", 'width="100%" height="50%"') },
      { svg: `<!DOCTYPE svg [<!ENTITY a "b">]>${svg("&a;")}` },
      { svg: svg("x".repeat(900_001)) },
      { svg: svg("<text>\ud83d</text>") },
    ])
      expect(pictured(said)).toBeNull();
  });

  it("takes a whole emoji, and refuses one a character reference splits", () => {
    expect(pictured({ svg: svg("<text>📈</text>") })).not.toBeNull();
    const split = pictured({ svg: svg("<text>&#xD83D;</text>") });
    expect(() => encodeURIComponent(split ?? "")).not.toThrow();
  });

  it("counts a copy as the engine finds it: its name decoded, and the first of two alike", () => {
    const grown = (name: (at: number) => string, after = "") =>
      Array.from(
        { length: 12 },
        (_, at) => `<g id="l${at + 1}">${`<use href="${name(at)}"/>`.repeat(10)}</g>`,
      ).join("") + after;
    const first = '<g id="l0"><path d="M0 0"/></g>';
    const coded = grown((at) => ` #%6c${at} `);
    expect(pictured({ svg: svg(first + coded) })).toBeNull();
    const again = Array.from({ length: 13 }, (_, at) => `<g id="l${at}"/>`).join("");
    expect(pictured({ svg: svg(first + grown((at) => `#l${at}`, again)) })).toBeNull();
  });

  it("takes copies of a shape, and refuses copies of copies that would never end drawing", () => {
    const glyphs = `<defs><path id="a" d="M0 0"/></defs><g id="t">${'<use href="#a"/>'.repeat(50)}</g>`;
    expect(pictured({ svg: svg(glyphs) })).not.toBeNull();
    const grown = Array.from(
      { length: 12 },
      (_, at) => `<g id="l${at + 1}">${`<use href="#l${at}"/>`.repeat(10)}</g>`,
    ).join("");
    expect(pictured({ svg: svg(`<g id="l0"><path d="M0 0"/></g>${grown}`) })).toBeNull();
    expect(pictured({ svg: svg('<g id="me"><use href="#me"/></g>') })).toBeNull();
    expect(pictured({ svg: svg('<use id="u" href="#u"/>') })).toBeNull();
    expect(
      pictured({ svg: svg('<g id="a"><use href="#b"/></g><g id="b"><use href="#a"/></g>') }),
    ).toBeNull();
  });
});
