import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({ pluginSave: vi.fn() }));

import { pluginSave } from "../api/plugins";
import { t } from "../locales";
import { BridgeRefusal } from "../plugins/bridge";
import { handOf } from "../plugins/gesture";
import { inert } from "../plugins/inert";
import { painted } from "../plugins/painting";
import { namedAfter, SAVE_METHOD, saves } from "../plugins/saving";

const save = vi.mocked(pluginSave);

const SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="9"/></svg>';
const NS = 'xmlns="http://www.w3.org/2000/svg"';
const XLINK = 'xmlns:xlink="http://www.w3.org/1999/xlink"';

const engine = {
  size: { wide: 100, tall: 50 },
  fail: false,
  noPen: false,
  noBlob: false,
  loaded: [] as string[],
  canvases: [] as { width: number; height: number }[],
  filled: [] as string[],
  asked: [] as { type: string | undefined; quality: unknown }[],
};

class Picture {
  onload: (() => void) | null = null;
  onerror: (() => void) | null = null;
  naturalWidth = 0;
  naturalHeight = 0;
  set src(value: string) {
    engine.loaded.push(value);
    queueMicrotask(() => {
      if (engine.fail) return this.onerror?.();
      this.naturalWidth = engine.size.wide;
      this.naturalHeight = engine.size.tall;
      this.onload?.();
    });
  }
}

beforeEach(() => {
  save.mockReset().mockResolvedValue({ answer: "done" });
  Object.assign(engine, {
    size: { wide: 100, tall: 50 },
    fail: false,
    noPen: false,
    noBlob: false,
    loaded: [],
    canvases: [],
    filled: [],
    asked: [],
  });
  vi.stubGlobal("Image", Picture);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (
    this: HTMLCanvasElement,
  ) {
    engine.canvases.push(this);
    if (engine.noPen) return null;
    const pen = {
      fillStyle: "",
      fillRect: () => engine.filled.push(String(pen.fillStyle)),
      drawImage: () => {},
    };
    return pen as unknown as CanvasRenderingContext2D;
  } as never);
  vi.spyOn(HTMLCanvasElement.prototype, "toBlob").mockImplementation(((
    done: (blob: Blob | null) => void,
    type?: string,
    quality?: unknown,
  ) => {
    engine.asked.push({ type, quality });
    done(
      engine.noBlob
        ? null
        : ({ arrayBuffer: async () => new Uint8Array([137, 80, 78, 71]).buffer } as Blob),
    );
  }) as never);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const pressed = handOf(() => true);

const run = (args: unknown, allowed: () => boolean = () => true) =>
  saves("my-plugin", allowed, pressed, () => "Doc")[SAVE_METHOD].run(args);

const refusal = async (promise: Promise<unknown>) => {
  const refused = (await promise.catch((error) => error)) as BridgeRefusal;
  expect(refused).toBeInstanceOf(BridgeRefusal);
  return refused.code;
};

describe("saves", () => {
  it("is guarded by ui.save and waits for the person's answer", () => {
    const method = saves(
      "p",
      () => true,
      pressed,
      () => "Doc",
    )[SAVE_METHOD];
    expect(SAVE_METHOD).toBe("ui.save");
    expect(method.permission).toBe("ui.save");
    expect(method.patient).toBe(true);
  });

  it("refuses a bad ask as invalid, even when not allowed, and asks nothing", async () => {
    const bad: unknown[] = [
      undefined,
      null,
      "x",
      7,
      {},
      { name: "a" },
      { name: "a", kind: "png" },
      { name: 1, kind: "txt", text: "x" },
      { name: "a".repeat(201), kind: "txt", text: "x" },
      { name: "a", kind: "exe", text: "x" },
      { name: "a", kind: "html", text: SVG },
      { name: "a", kind: 3, text: "x" },
      { name: "a", kind: "csv", svg: SVG },
      { name: "a", kind: "png", svg: SVG },
      { name: "a", kind: "png", text: SVG, svg: SVG },
      { name: "a", kind: "txt", text: "x", more: 1 },
      { name: "a", kind: "txt", text: 5 },
    ];
    for (const args of bad) {
      expect(await refusal(run(args)), JSON.stringify(args)).toBe("invalid");
      expect(await refusal(run(args, () => false)), JSON.stringify(args)).toBe("invalid");
    }
    expect(save).not.toHaveBeenCalled();
  });

  it("refuses text over 900000 characters as too big, and takes one of exactly that", async () => {
    for (const kind of ["txt", "svg", "png"])
      expect(await refusal(run({ name: "a", kind, text: "x".repeat(900_001) }))).toBe("too-big");
    expect(save).not.toHaveBeenCalled();

    await run({ name: "a", kind: "txt", text: "x".repeat(900_000) });

    expect(save.mock.calls[0][3]).toHaveLength(900_000);
  });

  it("refuses as invalid a drawing that is not a whole image, once allowed", async () => {
    for (const text of [
      "x",
      "not an image",
      "<svg",
      `<!DOCTYPE svg><svg ${NS} width="1" height="1"/>`,
      `<svg ${NS}/>`,
      "<div/>",
    ]) {
      for (const kind of ["png", "jpg", "svg"]) {
        expect(await refusal(run({ name: "a", kind, text })), `${kind} ${text}`).toBe("invalid");
      }
    }
    expect(save).not.toHaveBeenCalled();
    expect(engine.loaded).toEqual([]);
  });

  it("takes a name of 200 characters", async () => {
    await run({ name: "a".repeat(200), kind: "txt", text: "x" });
    expect(save).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["a name of the plugin's", { name: "ab\ud83d" }, "", "ab"],
    ["a title cut inside an emoji", {}, namedAfter(`${"a".repeat(119)}😀`, 0), "a".repeat(119)],
    ["a whole emoji", { name: "a😀" }, "", "a😀"],
  ])("hands over no half of a character: %s", async (_, named, title, kept) => {
    const { run: asked } = saves(
      "probe",
      () => true,
      pressed,
      () => title,
    )[SAVE_METHOD];
    await asked({ ...named, kind: "txt", text: "x" });
    expect(save.mock.calls[0][1]).toBe(kept);
  });

  it("refuses as denied when not allowed and asks nothing, paints nothing", async () => {
    for (const args of [
      { name: "a", kind: "txt", text: "x" },
      { name: "a", kind: "png", text: SVG },
      { name: "a", kind: "svg", text: SVG },
    ]) {
      expect(await refusal(run(args, () => false))).toBe("denied");
    }
    expect(save).not.toHaveBeenCalled();
    expect(engine.loaded).toEqual([]);
  });

  it("saves words as UTF-8 bytes and says whether it was saved", async () => {
    await expect(run({ name: "list", kind: "csv", text: "á,€\n😀" })).resolves.toEqual({
      answer: "done",
    });
    expect(save).toHaveBeenCalledWith(
      "my-plugin",
      "list",
      "csv",
      Array.from(new TextEncoder().encode("á,€\n😀")),
    );
    for (const kind of ["txt", "md"]) {
      save.mockClear();
      await run({ name: "n", kind, text: "" });
      expect(save).toHaveBeenCalledWith("my-plugin", "n", kind, []);
    }
  });

  it("answers declined when no place is chosen", async () => {
    save.mockResolvedValue({ answer: "declined" });
    await expect(run({ name: "a", kind: "txt", text: "x" })).resolves.toEqual({
      answer: "declined",
    });
  });

  it("saves an svg inert, as bytes of the image alone", async () => {
    const hostile = `<svg ${NS} width="10" height="10" onload="x()"><script>x()</script><rect width="1" onclick="y()"/></svg>`;
    await run({ name: "pic", kind: "svg", text: hostile });
    const [, , kind, bytes] = save.mock.calls[0];
    const text = new TextDecoder().decode(Uint8Array.from(bytes));
    expect(kind).toBe("svg");
    expect(text).toContain("<rect");
    expect(text).not.toMatch(/script|onload|onclick/i);
    expect(engine.loaded).toEqual([]);
  });

  it("leaves a processing instruction before the svg out of what it saves", async () => {
    const sheet = `<?xml-stylesheet href="http://evil.test/a.css"?><svg ${NS} width="10" height="10"/>`;
    await run({ name: "pic", kind: "svg", text: sheet });
    const text = new TextDecoder().decode(Uint8Array.from(save.mock.calls[0][3]));
    expect(text).not.toContain("evil.test");
    expect(text).toMatch(/^<svg/);
  });

  it("paints a png and a jpg through the engine and hands over the bytes", async () => {
    await run({ name: "pic", kind: "png", text: SVG });
    await run({ name: "pic", kind: "jpg", text: SVG });
    expect(save.mock.calls.map((one) => one.slice(0, 3))).toEqual([
      ["my-plugin", "pic", "png"],
      ["my-plugin", "pic", "jpg"],
    ]);
    expect(save.mock.calls[0][3]).toEqual([137, 80, 78, 71]);
    expect(engine.asked).toEqual([
      { type: "image/png", quality: 0.92 },
      { type: "image/jpeg", quality: 0.92 },
    ]);
    expect(engine.loaded[0]).toMatch(/^data:image\/svg\+xml;charset=utf-8,%3Csvg/);
  });

  it("keeps the code a command refuses with and turns any other into failed", async () => {
    for (const code of ["stopped", "invalid", "busy", "too-big"]) {
      save.mockRejectedValueOnce({ code });
      expect(await refusal(run({ name: "a", kind: "txt", text: "x" }))).toBe(code);
    }
    for (const error of [
      { code: "denied" },
      { code: "unwritable" },
      { code: "internal" },
      { code: 3 },
      new Error("boom"),
      "text",
      null,
      undefined,
    ]) {
      save.mockRejectedValueOnce(error);
      expect(await refusal(run({ name: "a", kind: "txt", text: "x" }))).toBe("failed");
    }
  });

  it("paints a picture at its own size, however large it says it is", async () => {
    const large = `<svg ${NS} width="10000" height="5000"/>`;

    await run({ name: "a", kind: "png", text: large });

    expect(decodeURIComponent(engine.loaded[0])).toContain('width="10000"');
    expect(decodeURIComponent(engine.loaded[0])).toContain('height="5000"');
  });

  it("refuses as invalid what the engine cannot paint", async () => {
    engine.fail = true;
    expect(await refusal(run({ name: "a", kind: "png", text: SVG }))).toBe("invalid");
    expect(save).not.toHaveBeenCalled();
  });
});

const lastCanvas = () => engine.canvases[engine.canvases.length - 1];

describe("an SVG with words in foreignObject", () => {
  it("is refused as SVG, since the words would be lost, and saved as PNG", async () => {
    const text = `<svg ${NS} width="10" height="10"><foreignObject><div xmlns="http://www.w3.org/1999/xhtml">Sur</div></foreignObject></svg>`;
    const refused = await run({ name: "a", kind: "svg", text }).catch((error) => error);
    expect(refused).toMatchObject({ code: "unfit", reason: { code: "svgLosesWords" } });
    expect(save).not.toHaveBeenCalled();
    await run({ name: "a", kind: "png", text });
    expect(save).toHaveBeenCalledOnce();
  });

  it("is refused as SVG when the element is written with a prefix", async () => {
    const text = `<svg:svg xmlns:svg="http://www.w3.org/2000/svg" width="10" height="10"><svg:foreignObject><div xmlns="http://www.w3.org/1999/xhtml">Sur</div></svg:foreignObject></svg:svg>`;
    const refused = await run({ name: "a", kind: "svg", text }).catch((error) => error);
    expect(refused).toMatchObject({ code: "unfit", reason: { code: "svgLosesWords" } });
    expect(save).not.toHaveBeenCalled();
  });

  it("is not taken for losing nothing when it cannot be read", async () => {
    const text = `<svg ${NS} width="10" height="10"><foreignObject><div>Sur<br></div></foreignObject></svg>`;
    const refused = await run({ name: "a", kind: "svg", text }).catch((error) => error);
    expect(refused).toMatchObject({ code: "invalid" });
    expect(save).not.toHaveBeenCalled();
  });

  it("is saved as SVG when the words are written beside it too", async () => {
    const text = `<svg ${NS} width="10" height="10"><switch><foreignObject><div xmlns="http://www.w3.org/1999/xhtml">Sur</div></foreignObject><text>Sur</text></switch></svg>`;
    await run({ name: "a", kind: "svg", text });
    expect(save).toHaveBeenCalledOnce();
  });
});

describe("painted", () => {
  const paint = (wide: number, tall: number, type: "image/png" | "image/jpeg" = "image/png") => {
    engine.size = { wide, tall };
    return painted(SVG, type);
  };

  it("draws at twice the size", async () => {
    await paint(100, 50);
    expect(lastCanvas()).toMatchObject({ width: 200, height: 100 });
  });

  it("rounds a fraction of a pixel up", async () => {
    await paint(10.2, 3.3);
    expect(lastCanvas()).toMatchObject({ width: 21, height: 7 });
  });

  it("keeps a side under 16384 pixels", async () => {
    await paint(20_000, 10);
    const canvas = lastCanvas();
    expect(canvas?.width).toBe(16_384);
    expect(canvas?.height).toBe(9);
  });

  it("keeps the area under 16 million pixels", async () => {
    await paint(10_000, 10_000);
    const canvas = lastCanvas();
    expect(canvas?.width).toBe(4_000);
    expect(canvas?.height).toBe(4_000);
  });

  it("scales up to twice only when it all fits", async () => {
    await paint(3_000, 1_000);
    const canvas = lastCanvas();
    expect(canvas?.width).toBe(6_000);
    expect(canvas?.height).toBe(2_000);
    await paint(4_000, 3_000);
    const wide = lastCanvas();
    expect((wide?.width ?? 0) * (wide?.height ?? 0)).toBeLessThan(16_010_000);
    expect(wide?.width).toBeLessThan(8_000);
  });

  it("puts a jpg on white and leaves a png clear", async () => {
    await paint(10, 10, "image/jpeg");
    expect(engine.filled).toEqual(["#ffffff"]);
    await paint(10, 10, "image/png");
    expect(engine.filled).toEqual(["#ffffff"]);
  });

  it("refuses as invalid with no pen, with no blob and with an image that fails", async () => {
    engine.noPen = true;
    expect(await refusal(painted(SVG, "image/png"))).toBe("invalid");
    engine.noPen = false;
    engine.noBlob = true;
    expect(await refusal(painted(SVG, "image/png"))).toBe("invalid");
    engine.noBlob = false;
    engine.fail = true;
    expect(await refusal(painted(SVG, "image/png"))).toBe("invalid");
  });
});

describe("inert", () => {
  const svg = (inside: string, attrs = "") =>
    `<svg ${NS} ${XLINK} width="10" height="10"${attrs}>${inside}</svg>`;

  it("removes scripts and what runs", () => {
    for (const inside of [
      "<script>x()</script>",
      '<script href="http://e/x.js"/>',
      "<g><defs><script>x()</script></defs></g>",
      '<foreignObject><div xmlns="http://www.w3.org/1999/xhtml">x</div></foreignObject>',
      "<iframe/>",
      '<rect><animate attributeName="href" to="http://e/"/></rect>',
      '<rect><set attributeName="onclick" to="x()"/></rect>',
      "<animateTransform/><animateMotion/>",
      "<handler/><listener/>",
    ]) {
      expect(inert(svg(inside)), inside).not.toMatch(
        /script|foreignObject|iframe|animate|<set|handler|listener|href/i,
      );
    }
  });

  it("removes a script of another prefix and keeps its siblings", () => {
    const out = inert(svg('<s:script xmlns:s="http://www.w3.org/2000/svg">x()</s:script><rect/>'));
    expect(out).not.toMatch(/script/);
    expect(out).toContain("<rect/>");
  });

  it("removes every on* handler, in any case", () => {
    const out = inert(
      svg('<rect onclick="x()" onmouseover="x()" ONLOAD="x()" width="1"/>', ' onload="x()"'),
    );
    expect(out).not.toMatch(/on[a-z]+=/i);
    expect(out).toContain('width="1"');
  });

  it("removes a link that leaves, whatever its prefix", () => {
    for (const link of [
      'href="http://e/a.png"',
      'href="https://e/a.png"',
      'href="//e/a.png"',
      'href="javascript:x()"',
      'href="data:text/html,x"',
      'href="file:///c:/a"',
      'href=" http://e/"',
      'xlink:href="http://e/a.png"',
      'xlink:href="javascript:x()"',
      'xlink:href="data:image2/png,x"',
      'src="http://e/a.png"',
      'xlink:src="http://e/a.png"',
      'HREF="http://e/a.png"',
      'href="relative/a.png"',
    ]) {
      const out = inert(svg(`<image ${link} width="1"/>`));
      expect(out, link).not.toMatch(/href|src=/i);
      expect(out, link).toContain('width="1"');
    }
  });

  it("removes a style that imports or fetches, and keeps one that does not", () => {
    for (const css of [
      "@import url(http://e/a.css);",
      '@import "http://e/a.css";',
      "@IMPORT 'a.css';",
      "rect{fill:url(http://e/a.png)}",
      "rect{fill:url( 'http://e/a.png' )}",
      'rect{fill:URL("http://e/a.png")}',
      "rect{fill:url(a.png)}",
      "rect{fill:url(data:text/html,x)}",
      "rect{fill:url(#a)} g{fill:url(http://e/)}",
      "rect{fill:red}@import 'a.css';",
    ]) {
      expect(inert(svg(`<style>${css}</style><rect/>`)), css).toBe(svg("<rect/>"));
    }
    const plain = svg("<style>rect{fill:red;stroke:#00f}.a{opacity:.5}</style><rect/>");
    expect(inert(plain)).toBe(plain);
  });

  it("removes a style that fetches with no url( of its own, and any call it does not know", () => {
    for (const css of [
      'svg{background:image-set("http://e/a.png" 1x)}',
      'svg{background:-webkit-image-set("http://e/a.png" 1x)}',
      'svg{background:src("http://e/a.png")}',
      'svg{background:image("http://e/a.png")}',
      'svg{background:IMAGE-SET("http://e/a.png" 1x)}',
      "svg{background:url(/**/#a)}",
      '@namespace "http://e/";',
      '@font-face{font-family:x;src:local("x")}',
      "@-moz-document url-prefix(http://e/){rect{fill:red}}",
    ]) {
      expect(inert(svg(`<style>${css}</style><rect/>`)), css).toBe(svg("<rect/>"));
      const on = inert(svg('<rect width="1"/>').replace("<rect", `<rect style='${css}'`));
      expect(on, css).toBe(svg('<rect width="1"/>'));
    }
  });

  it("removes what is not of an svg, wherever it hangs", () => {
    const html = 'xmlns="http://www.w3.org/1999/xhtml"';
    for (const inside of [
      `<img ${html} srcset="http://e/a.png 1x"/>`,
      `<object ${html} data="http://e/a.svg"/>`,
      `<video ${html} poster="http://e/a.png"/>`,
      `<link ${html} rel="stylesheet" href="http://e/a.css"/>`,
      `<metadata><img ${html} srcset="http://e/a.png 1x"/></metadata>`,
      `<g><style ${html}>@import "http://e/a.css";</style></g>`,
      '<audio data="http://e/a.mp3"/>',
      '<cursor href="#r"/>',
    ]) {
      const out = inert(svg(`${inside}<rect/>`));
      expect(out, inside).not.toMatch(/http:\/\/e|xhtml|audio|cursor/);
      expect(out, inside).toContain("<rect/>");
    }
  });

  it("removes a base that would send what points inside elsewhere", () => {
    const out = inert(svg('<g xml:base="http://e/a.svg"><use href="#r"/></g>'));
    expect(out).toBe(svg('<g><use href="#r"/></g>'));
  });

  it("lets only an image hold an image of its own", () => {
    const data = "data:image/svg+xml,x";
    const out = inert(svg(`<use href="${data}"/><image href="${data}"/>`));
    expect(out).toBe(svg(`<use/><image href="${data}"/>`));
  });

  it("keeps the calls a drawing styles itself with, and words that only look like one", () => {
    const kept = svg(
      "<style>@keyframes dash{to{stroke-dashoffset:0}}" +
        "@media (min-width:1px){.a:not(.b)&gt;path{fill:rgba(0,0,0,.5);filter:drop-shadow(1px 1px 2px hsl(1,2%,3%))}}" +
        ".c{animation:dash 1s cubic-bezier(0,0,1,1);width:calc(1px + var(--w));stroke:url(#g)}</style>" +
        '<g id="n(1)" aria-label="mail a@b.c (now)" transform="translate(1, 2) rotate(3)"><rect/></g>',
    );
    expect(inert(kept)).toBe(kept);
  });

  it("removes a style in a CDATA section the same way", () => {
    const out = inert(svg("<style><![CDATA[@import url(http://e/a.css);]]></style><rect/>"));
    expect(out).toBe(svg("<rect/>"));
  });

  it("removes an attribute that fetches from outside", () => {
    for (const attr of [
      'style="fill:url(http://e/a.png)"',
      'fill="url(http://e/a.svg#x)"',
      'filter="url(//e/a.svg#x)"',
      'style="background:url( &quot;http://e/a&quot; )"',
      'style="@import url(a.css)"',
      'clip-path="URL(a.svg#x)"',
    ]) {
      const out = inert(svg(`<rect ${attr} width="1"/>`));
      expect(out, attr).not.toMatch(/url|import/i);
      expect(out, attr).toContain('width="1"');
    }
  });

  it("removes any backslash in a style or a value, which can spell another way", () => {
    for (const css of [
      "@\\69mport url(a.css);",
      "rect{fill:\\75rl(http://e/)}",
      "rect{fill:u\\72l(http://e/)}",
      "rect{content:\\@import}",
    ]) {
      expect(inert(svg(`<style>${css}</style><rect/>`)), css).toBe(svg("<rect/>"));
    }
    const out = inert(svg('<rect style="fill:\\75rl(http://e/)" width="1"/>'));
    expect(out).not.toMatch(/style=/);
    expect(out).toContain('width="1"');
  });

  it("keeps what points inside or is an image of its own", () => {
    const kept = svg(
      '<defs><clipPath id="c"><rect width="1"/></clipPath><linearGradient id="g"><stop offset="0"/></linearGradient><rect id="r" width="2"/></defs>' +
        '<use href="#r"/><use xlink:href="#r"/><use href=" #r"/>' +
        '<rect clip-path="url(#c)" fill="url(#g)" style="fill:url(#g);stroke:red"/>' +
        '<rect style="fill:url(&quot;#g&quot;)"/><rect fill="url( #g )"/>' +
        '<image href="data:image/png;base64,AAAA" width="1"/>' +
        '<image xlink:href="DATA:IMAGE/png;base64,AAAA" width="1"/>' +
        '<rect style="fill:url(data:image/png;base64,AAAA)"/>' +
        '<style>rect{fill:url(#g)}</style><a href="#r"><text>a</text></a>',
    );
    expect(inert(kept)).toBe(kept);
  });

  it("keeps the shape and text it draws", () => {
    const drawn = svg(
      '<g transform="scale(2)"><path d="M0 0L5 5Z" fill="#f00"/><text x="1" y="2">Hi &amp; bye</text></g>',
    );
    expect(inert(drawn)).toBe(drawn);
  });
});

describe("saves without a name", () => {
  const named = vi.fn<() => Promise<string>>();
  const runNamed = (args: unknown, allowed: () => boolean = () => true) =>
    saves("my-plugin", allowed, pressed, named)[SAVE_METHOD].run(args);

  beforeEach(() => named.mockReset().mockResolvedValue("Doc-2"));

  it("is named by Tisty where there is a document, for each kind", async () => {
    await runNamed({ kind: "svg", text: SVG });
    await runNamed({ kind: "png", text: SVG });
    await runNamed({ kind: "txt", text: "x" });

    expect(save.mock.calls.map(([, name, kind]) => [name, kind])).toEqual([
      ["Doc-2", "svg"],
      ["Doc-2", "png"],
      ["Doc-2", "txt"],
    ]);
    expect(save.mock.calls[0][0]).toBe("my-plugin");
  });

  it("keeps the name a plugin gives, and asks nobody for another", async () => {
    await runNamed({ name: "mine", kind: "txt", text: "x" });

    expect(save.mock.calls[0][1]).toBe("mine");
    expect(named).not.toHaveBeenCalled();
  });

  it("takes an empty name for a name, which is no missing one", async () => {
    await runNamed({ name: "", kind: "txt", text: "x" });

    expect(save.mock.calls[0][1]).toBe("");
    expect(named).not.toHaveBeenCalled();
  });

  it("refuses a name that is not words even where it could name the file", async () => {
    for (const name of [null, 3, {}, "a".repeat(201)])
      expect(await refusal(runNamed({ name, kind: "txt", text: "x" }))).toBe("invalid");
    expect(save).not.toHaveBeenCalled();
    expect(named).not.toHaveBeenCalled();
  });

  it("is denied without a press of the person, and the name is not even asked", async () => {
    expect(await refusal(runNamed({ kind: "txt", text: "x" }, () => false))).toBe("denied");
    expect(named).not.toHaveBeenCalled();
    expect(save).not.toHaveBeenCalled();
  });

  it("says what Tisty said when the person leaves the dialog", async () => {
    save.mockResolvedValue({ answer: "declined" });

    await expect(runNamed({ kind: "txt", text: "x" })).resolves.toEqual({ answer: "declined" });
  });
});

describe("namedAfter", () => {
  const untitled = t("untitledDoc");

  it("is the title for the first block and counts the ones after it from two", () => {
    expect(namedAfter("Doc", 0)).toBe("Doc");
    expect(namedAfter("Doc", 1)).toBe("Doc-2");
    expect(namedAfter("Doc", 2)).toBe("Doc-3");
  });

  it("names a document without a title as Tisty does", () => {
    expect(namedAfter("", 0)).toBe(untitled);
    expect(namedAfter("   ", 1)).toBe(`${untitled}-2`);
    expect(namedAfter('/\\:*?"<>|', 0)).toBe(untitled);
    expect(namedAfter("\u0000\u001f", 2)).toBe(`${untitled}-3`);
  });

  it("drops what a file cannot be named with and trims", () => {
    expect(namedAfter(' a/b:c*d?"e<f>g|h\\i ', 0)).toBe("abcdefghi");
    expect(namedAfter("Plan\u0007 2026", 1)).toBe("Plan 2026-2");
  });

  it.each([
    ["Doc", 0, "Doc"],
    ["Doc", 1, "Doc-2"],
    ["Doc", 4, "Doc-5"],
    ["", 0, t("untitledDoc")],
    ["", 3, `${t("untitledDoc")}-4`],
    ["///", 0, t("untitledDoc")],
    ["///", 2, `${t("untitledDoc")}-3`],
    ["a/b: c", 1, "ab c-2"],
    ['"Plan" <v2> | final?', 0, "Plan v2  final"],
    ["  padded  ", 2, "padded-3"],
    ["tab\there", 0, "tabhere"],
    ["línea ñandú 日本", 1, "línea ñandú 日本-2"],
  ])("is the title with what no file takes left out: %j, the %i-th", (title, nth, name) => {
    expect(namedAfter(title, nth)).toBe(name);
  });

  it("keeps the whole name within 120 characters, the count after the title included", () => {
    expect(namedAfter("a".repeat(300), 0)).toBe("a".repeat(120));
    expect(namedAfter("a".repeat(300), 1)).toBe(`${"a".repeat(118)}-2`);
    expect(namedAfter("a".repeat(300), 99)).toBe(`${"a".repeat(116)}-100`);
    expect(namedAfter("a".repeat(300), 99)).toHaveLength(120);
  });
});
