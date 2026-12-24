import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { above } from "./above";

const drawn = vi.hoisted(() => ({
  html: "",
  asked: [] as unknown[],
  said: {} as { letters?: number; whole?: boolean },
}));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  docDrawn: () => Promise.resolve(drawn.html),
}));
vi.mock("../plugins/pictures", async (original) => ({
  ...(await original<typeof import("../plugins/pictures")>()),
  blockPictures: async (asked: { language: string; source: string }[], width: number) => {
    drawn.asked.push({ asked, width });
    return new Map(
      asked
        .filter((one) => one.language === "charts")
        .map((one) => [
          `${one.language}\n${one.source}`,
          {
            svg: `<svg xmlns="x"><script>"${one.source}"</script></svg>`,
            title: "Chart",
            ...drawn.said,
          },
        ]),
    );
  },
}));

import { guideFiles } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { webPage } from "../ui/webPage";
import { type Drawing, drawingsForWord } from "../ui/wordDrawings";

const htmlOf = async (...asked: Parameters<typeof webPage>) => (await webPage(...asked)).html;

const FENCE = (lang: string, source: string, cls = "code") =>
  `<figure class="${cls}"><pre><code class="language-${lang}">${source}</code></pre></figure>`;
const read = (made: string) => new DOMParser().parseFromString(made, "text/html");

const charts = {
  id: "charts",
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
beforeEach(() => {
  setOpen([official]);
  drawn.asked = [];
  drawn.said = {};
});

describe("a plugin's block on paper", () => {
  it("is an image of what the plugin drew, never its markup, and turns its sheet as the code did", async () => {
    drawn.html = `${FENCE("charts", "a=1", "code turned")}${FENCE("rust", "fn a() {}")}`;
    const made = read(await htmlOf(["x"], "x", { leaf: "a4" }));
    const figure = made.querySelector("figure.plugin-block");
    const image = figure?.querySelector("img");

    expect(figure?.className).toBe("plugin-block turned");
    expect(decodeURIComponent(image?.getAttribute("src") ?? "")).toContain('"a=1"');
    expect(image?.getAttribute("src")).toMatch(/^data:image\/svg\+xml;charset=utf-8,%3Csvg/);
    expect(image?.getAttribute("alt")).toBe("Chart");
    expect(image?.getAttribute("style")).toMatch(/max-height:\s*\d+(\.\d+)?px/);
    expect(made.querySelector("svg script")).toBeNull();
    expect(made.querySelectorAll("figure.code")).toHaveLength(1);
    expect(made.querySelector("figure.code")?.textContent).toContain("fn a() {}");
    expect((drawn.asked[0] as { width: number }).width).toBeGreaterThan(300);
  });

  it("is an image 740 wide on a web page, with no height held and nothing of the plugin's markup", async () => {
    drawn.html = `${FENCE("charts", "a=1")}${FENCE("rust", "fn a() {}")}`;
    const made = read(await htmlOf(["x"], "x"));
    const image = made.querySelector("figure.plugin-block img");

    expect(drawn.asked).toHaveLength(1);
    expect((drawn.asked[0] as { width: number }).width).toBe(740);
    expect(decodeURIComponent(image?.getAttribute("src") ?? "")).toContain('"a=1"');
    expect(image?.getAttribute("alt")).toBe("Chart");
    expect(image?.getAttribute("style")).toContain("width:auto");
    expect(image?.getAttribute("style")).toContain("max-width:100%");
    expect(image?.getAttribute("style")).toContain("max-height:none");
    for (const said of ["padding:0", "border:0", "background:none"])
      expect(image?.getAttribute("style")).toContain(said);
    expect(image?.parentElement?.style.overflowX).toBe("");
    expect(made.querySelector("svg script")).toBeNull();
    expect(made.querySelectorAll("figure.code")).toHaveLength(1);
    expect(made.querySelector("figure.code")?.textContent).toContain("fn a() {}");
  });

  it("is as wide in the page's letters as the plugin says, within its room, on paper", async () => {
    drawn.said = { letters: 24 };
    drawn.html = FENCE("charts", "a=1");
    const made = read(await htmlOf(["x"], "x", { leaf: "a4" }));
    const style = made.querySelector("figure.plugin-block img")?.getAttribute("style");

    expect(style).toContain("width:24em;");
    expect(style).toContain("max-width:100%");
    expect(style).toContain("max-height:none");
    expect(made.querySelector("figure.plugin-block")?.getAttribute("style") ?? "").not.toContain(
      "overflow",
    );
  });

  it("keeps a height cap on paper only for a picture that does not say its letters", async () => {
    drawn.html = FENCE("charts", "a=1");
    const made = read(await htmlOf(["x"], "x", { leaf: "a4" }));
    const style = made.querySelector("figure.plugin-block img")?.getAttribute("style");

    expect(style).toMatch(/max-height:\s*\d+(\.\d+)?px/);
  });

  it("is as wide as the plugin says on a web page, and the figure scrolls across what does not fit", async () => {
    drawn.said = { letters: 24 };
    drawn.html = FENCE("charts", "a=1");
    const made = read(await htmlOf(["x"], "x"));
    const figure = made.querySelector<HTMLElement>("figure.plugin-block");
    const style = figure?.querySelector("img")?.getAttribute("style");

    expect(style).toContain("width:24em;");
    expect(style).toContain("max-width:none");
    expect(style).toContain("max-height:none");
    expect(figure?.style.overflowX).toBe("auto");
  });

  it("fits a narrower room without scrolling on a web page when the plugin says it is seen whole", async () => {
    drawn.said = { letters: 24, whole: true };
    drawn.html = FENCE("charts", "a=1");
    const made = read(await htmlOf(["x"], "x"));
    const figure = made.querySelector<HTMLElement>("figure.plugin-block");
    const style = figure?.querySelector("img")?.getAttribute("style");

    expect(style).toContain("width:24em;");
    expect(style).toContain("max-width:100%");
    expect(figure?.style.overflowX).toBe("");
  });

  it("answers by itself every frame and limit the page's sheet puts on a photo, on paper and on the web", async () => {
    const sheet = readFileSync(above("packages/tisty-sheet/src/page.css"), "utf8");
    const photo = /^img \{([^}]*)\}/m.exec(sheet)?.[1] ?? "";
    const set = [...photo.matchAll(/^\s*([a-z-]+):/gm)].map(([, name]) => name);
    expect(set).toEqual(expect.arrayContaining(["max-height", "padding", "border", "background"]));
    drawn.said = { letters: 13 };
    drawn.html = FENCE("charts", "a=1");

    for (const leaf of [{ leaf: "a4" } as const, undefined]) {
      const made = read(await htmlOf(["x"], "x", leaf));
      const style = made.querySelector("figure.plugin-block img")?.getAttribute("style") ?? "";
      const said = new Map(style.split(";").map((one) => one.split(":") as [string, string]));
      for (const name of set.filter((one) => one !== "box-sizing"))
        expect(said.has(name), `${name} is left to the sheet`).toBe(true);
      for (const [name, value] of [
        ["max-height", "none"],
        ["padding", "0"],
        ["border", "0"],
        ["border-radius", "0"],
        ["background", "none"],
      ])
        expect(said.get(name)).toBe(value);
    }
  });

  it("fits a wide one to the sheet when the web page itself is printed", async () => {
    drawn.said = { letters: 240 };
    drawn.html = FENCE("charts", "a=1");
    const web = read(await htmlOf(["x"], "x"));
    const rule = [...web.querySelectorAll("style")]
      .map((one) => one.textContent ?? "")
      .find((one) => one.startsWith("@media print{figure.plugin-block"));

    expect(rule).toContain("figure.plugin-block{overflow:visible!important}");
    expect(rule).toContain("figure.plugin-block>img{max-width:100%!important}");
    drawn.html = FENCE("rust", "fn a() {}");
    expect(await htmlOf(["x"], "x")).not.toContain("figure.plugin-block{");
  });

  it("leaves the document's own pictures as the sheet draws them", async () => {
    const own = '<img src="data:image/png;base64,AA==" alt="mine">';
    drawn.html = `${own}${FENCE("charts", "a=1")}`;
    for (const leaf of [{ leaf: "a4" } as const, undefined]) {
      const made = read(await htmlOf(["x"], "x", leaf));
      const mine = made.querySelector('img[alt="mine"]');
      expect(mine?.hasAttribute("style")).toBe(false);
      expect(mine?.closest("figure.plugin-block")).toBeNull();
    }
  });

  it("stays as its code on a web page when the plugin draws nothing", async () => {
    drawn.html = FENCE("other", "a=1");
    const made = read(await htmlOf(["x"], "x"));
    expect(made.querySelector("figure.code code")?.textContent).toBe("a=1");
    expect(made.querySelector("figure.plugin-block")).toBeNull();
  });
});

describe("a plugin's block in Word", () => {
  it("goes with its language, apart from a diagram that says the same, and once", async () => {
    setOpen([official]);
    guideFiles(["guide.md"]);
    const source = "graph TD";
    const body = `<figure class="diagram"><pre><code>${source}</code></pre></figure>${FENCE("charts", `${source}\n`)}${FENCE("charts", `${source}\n`)}${FENCE("rust", source)}`;
    const { drawings: out } = await drawingsForWord(["x"], {
      file: "guide.md",
      drawn: async () => body,
      draw: async () => "<svg/>",
      raster: async () => "diagram",
      shot: async (svg) => (svg.includes(source) ? "block" : null),
    });
    expect(out).toEqual([
      { source, png: "diagram" },
      { language: "charts", source, png: "block" },
    ]);
  });

  it("takes the drawing at the size its SVG says, whatever letters or whole it came with", async () => {
    const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="320" height="80"/>';
    const seen: string[] = [];
    const { drawings: out } = await drawingsForWord(["x"], {
      drawn: async () => FENCE("charts", "a"),
      draw: async () => null,
      pictures: async () =>
        new Map([["charts\na", { svg, title: "Chart", letters: 24, whole: true }]]),
      shot: async (said) => {
        seen.push(said);
        return "block";
      },
    });

    expect(seen).toEqual([svg]);
    expect(out).toEqual([{ language: "charts", source: "a", png: "block" }]);
  });

  it("leaves as its code what could not be drawn, without losing the diagrams", async () => {
    setOpen([official]);
    guideFiles(["guide.md"]);
    const body = `<figure class="diagram"><pre><code>d</code></pre></figure>${FENCE("charts", "a")}`;
    const ways = {
      file: "guide.md",
      drawn: async () => body,
      draw: async () => "<svg/>",
      raster: async () => "d",
    };
    const only = { drawings: [{ source: "d", png: "d" }] as Drawing[], notDrawn: 1 };
    expect(await drawingsForWord(["x"], { ...ways, shot: async () => null })).toEqual(only);
    const pictures = () => Promise.reject(new Error("no"));
    expect(await drawingsForWord(["x"], { ...ways, pictures })).toEqual(only);
  });
});

describe("a book whose pages are not all lent to the same plugins", () => {
  const book = () => {
    drawn.html = FENCE("charts", "same");
    setOpen([charts]);
  };

  it("hands over only the blocks of the page that is lent, and leaves the same words as code in the other", async () => {
    book();
    const lent = [[], [charts]];
    const made = read(await htmlOf(["locked", "open"], "x", undefined, undefined, undefined, lent));
    expect(drawn.asked).toHaveLength(1);
    expect((drawn.asked[0] as { asked: unknown[] }).asked).toHaveLength(1);
    const figures = Array.from(made.querySelectorAll("figure"), (one) => one.className);
    expect(figures).toEqual(["code", "plugin-block"]);
  });

  it("hands over nothing where nobody said whom a page is lent to, nor on a sheet", async () => {
    book();
    for (const sheet of [undefined, { leaf: "a4" as const }]) {
      drawn.asked = [];
      const made = read(await htmlOf(["x", "y"], "x", sheet));
      expect(made.querySelectorAll("figure.code")).toHaveLength(2);
      expect(drawn.asked).toEqual([{ asked: [], width: expect.any(Number) }]);
    }
  });

  it("asks for Word only the blocks of the pages lent", async () => {
    const asked: unknown[] = [];
    const ways = {
      drawn: async (body: string) => FENCE("charts", body),
      draw: async () => null,
      pictures: async (blocks: readonly unknown[]) => {
        asked.push(blocks);
        return new Map();
      },
    };
    setOpen([charts]);
    await drawingsForWord(["locked", "open"], { ...ways, lent: [[], [charts]] });
    await drawingsForWord(["nobody said"], ways);
    expect(asked).toEqual([[{ language: "charts", source: "open" }]]);
  });
});
