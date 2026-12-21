import { beforeEach, describe, expect, it, vi } from "vitest";

const drawn = vi.hoisted(() => ({ html: "", asked: [] as unknown[] }));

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
          { svg: `<svg xmlns="x"><script>"${one.source}"</script></svg>`, title: "Chart" },
        ]),
    );
  },
}));

import { webPage } from "../ui/webPage";
import { drawingsForWord } from "../ui/wordDrawings";

const FENCE = (lang: string, source: string, cls = "code") =>
  `<figure class="${cls}"><pre><code class="language-${lang}">${source}</code></pre></figure>`;
const read = (made: string) => new DOMParser().parseFromString(made, "text/html");

beforeEach(() => {
  drawn.asked = [];
});

describe("a plugin's block on paper", () => {
  it("is an image of what the plugin drew, never its markup, and turns its sheet as the code did", async () => {
    drawn.html = `${FENCE("charts", "a=1", "code turned")}${FENCE("rust", "fn a() {}")}`;
    const made = read(await webPage(["x"], "x", { leaf: "a4" }));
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
    const made = read(await webPage(["x"], "x"));
    const image = made.querySelector("figure.plugin-block img");

    expect(drawn.asked).toHaveLength(1);
    expect((drawn.asked[0] as { width: number }).width).toBe(740);
    expect(decodeURIComponent(image?.getAttribute("src") ?? "")).toContain('"a=1"');
    expect(image?.getAttribute("alt")).toBe("Chart");
    expect(image?.getAttribute("style")).toContain("max-width:100%");
    expect(image?.getAttribute("style")).not.toContain("max-height");
    expect(made.querySelector("svg script")).toBeNull();
    expect(made.querySelectorAll("figure.code")).toHaveLength(1);
    expect(made.querySelector("figure.code")?.textContent).toContain("fn a() {}");
  });

  it("stays as its code on a web page when the plugin draws nothing", async () => {
    drawn.html = FENCE("other", "a=1");
    const made = read(await webPage(["x"], "x"));
    expect(made.querySelector("figure.code code")?.textContent).toBe("a=1");
    expect(made.querySelector("figure.plugin-block")).toBeNull();
  });
});

describe("a plugin's block in Word", () => {
  it("goes with its language, apart from a diagram that says the same, and once", async () => {
    const source = "graph TD";
    const body = `<figure class="diagram"><pre><code>${source}</code></pre></figure>${FENCE("charts", `${source}\n`)}${FENCE("charts", `${source}\n`)}${FENCE("rust", source)}`;
    const out = await drawingsForWord(["x"], {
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

  it("leaves as its code what could not be drawn, without losing the diagrams", async () => {
    const body = `<figure class="diagram"><pre><code>d</code></pre></figure>${FENCE("charts", "a")}`;
    const ways = { drawn: async () => body, draw: async () => "<svg/>", raster: async () => "d" };
    const only = [{ source: "d", png: "d" }];
    expect(await drawingsForWord(["x"], { ...ways, shot: async () => null })).toEqual(only);
    const pictures = () => Promise.reject(new Error("no"));
    expect(await drawingsForWord(["x"], { ...ways, pictures })).toEqual(only);
  });
});
