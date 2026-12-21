import { checkHtml } from "@tisty/contracts";
import { afterEach, describe, expect, it, vi } from "vitest";
import { finished } from "../src/finishing";
import { flattened } from "../src/flattening";

afterEach(() => {
  document.head.innerHTML = "";
  document.body.innerHTML = "";
});

const NOT_DRAWN = "Not drawn";
const drawnBy =
  (svg: (dark: boolean) => string | null) =>
  async (_: string, dark: boolean): Promise<string | null> =>
    svg(dark);

const DRAWING = (dark: boolean) =>
  `<svg xmlns="http://www.w3.org/2000/svg" id="m" class="flowchart" viewBox="0 0 100 50" style="max-width:100px" role="graphics-document"><style>#m .node{fill:${dark ? "#000" : "#fff"};}</style><defs><marker id="a" viewBox="0 0 1 1" refX="1" refY="1" markerWidth="1" markerHeight="1" orient="auto"><path d="M0 0" class="arrow"></path></marker><marker id="unused"><path d="M0 0"></path></marker><filter id="s"><feDropShadow></feDropShadow></filter></defs><g class="node" id="n1" data-id="x"><rect class="box" x="1" y="2" width="3" height="4" style="stroke:#333"></rect><text x="1" y="1"><tspan x="1">Hola</tspan></text><path d="M0 0" marker-end="url(#a)"></path></g><switch><foreignObject><div>x</div></foreignObject><text>y</text></switch><a xlink:href="https://a.example"><circle cx="1" cy="1" r="1"></circle></a></svg>`;

const mermaid = (source: string) =>
  `<figure class="diagram"><pre><code class="language-mermaid">${source}</code></pre></figure>`;

describe("a document finished to travel", () => {
  it("colours its code the way the contract says", async () => {
    const { html } = await finished(
      '<figure class="code"><pre><code class="language-ts">class A extends B { f() { g(); } }</code></pre></figure>',
    );
    expect(html).toContain("hljs-title");
    expect(html).toContain("class_");
    expect(checkHtml(html)).toEqual([]);
  });

  it("leaves code it does not know as it is, a block past its limit too", async () => {
    const { html } = await finished(
      '<figure class="code"><pre><code class="language-nope">x</code></pre></figure><figure class="code"><pre><code class="language-widget">&lt;div&gt;&lt;/div&gt;</code></pre></figure>',
    );
    expect(html).not.toContain("hljs");
    expect(checkHtml(html)).toEqual([]);
  });

  it("colours code in every language that holds another, with nothing the contract does not know", async () => {
    const blocks = [
      [
        "html",
        "&lt;script&gt;let a = 1;&lt;/script&gt;&lt;style&gt;p { color: red; }&lt;/style&gt;",
      ],
      ["shell", "$ ls -la"],
      ["js", "const a = html`&lt;p&gt;${b}&lt;/p&gt;`;"],
      ["python-repl", "&gt;&gt;&gt; print(1)"],
      ["php-template", "&lt;?php echo 1; ?&gt;&lt;p&gt;a&lt;/p&gt;"],
    ];
    for (const [tongue, said] of blocks) {
      const { html } = await finished(
        `<figure class="code"><pre><code class="language-${tongue}">${said}</code></pre></figure>`,
      );
      expect(html, tongue).toContain("hljs-");
      expect(checkHtml(html), tongue).toEqual([]);
    }
  });

  it("draws an icon so whoever reads needs no set of its own", async () => {
    const { html } = await finished(
      '<p><span class="ico" data-ico="clock" data-hue="red" title="clock"></span><span class="ico" data-ico="nope" data-hue="" title="nope"></span></p>',
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    const [known, unknown] = page.querySelectorAll("span.ico");
    expect(known.querySelector("svg")?.getAttribute("stroke")).toBe("currentColor");
    expect(known.querySelector("circle")).not.toBeNull();
    expect(unknown.querySelector("svg")).toBeNull();
    expect(checkHtml(html)).toEqual([]);
  });

  it("leaves no class where a solid glyph wore one", async () => {
    const { html } = await finished('<span class="ico" data-ico="star"></span>');
    expect(html).not.toContain("solid");
    expect(checkHtml(html)).toEqual([]);
  });

  it("gives each diagram both drawings, and they share no name", async () => {
    const { html, notDrawn } = await finished(
      mermaid("graph") + mermaid("graph"),
      drawnBy(DRAWING),
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    expect(notDrawn).toBe(0);
    const figures = page.querySelectorAll("figure.diagram");
    expect(figures).toHaveLength(2);
    for (const figure of figures) {
      const themes = [...figure.querySelectorAll("svg")].map((one) =>
        one.getAttribute("data-theme"),
      );
      expect(themes).toEqual(["light", "dark"]);
    }
    const ids = [...page.querySelectorAll("[id]")].map((one) => one.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(checkHtml(html)).toEqual([]);
  });

  it("ends a line where a label says so, in both drawings, and still holds", async () => {
    const { html, notDrawn } = await finished(mermaid("graph LR\n  A[Uno&lt;br/&gt;dos] --&gt; B"));
    const page = new DOMParser().parseFromString(html, "text/html");
    expect(notDrawn).toBe(0);
    const drawings = page.querySelectorAll("figure.diagram svg");
    expect(drawings).toHaveLength(2);
    for (const one of drawings) {
      const words = [...one.querySelectorAll("text")].map((text) => text.textContent);
      expect(words).toEqual(expect.arrayContaining(["Uno", "dos"]));
      expect(one.textContent).not.toMatch(/<\s*br/i);
    }
    expect(checkHtml(html)).toEqual([]);
  });

  it("names what it draws apart from what another document draws", async () => {
    document.head.innerHTML = "<style>path{marker-end:url(#a)}</style>";
    const ids = async (source: string) => {
      const { html } = await finished(mermaid(source), drawnBy(DRAWING));
      const page = new DOMParser().parseFromString(html, "text/html");
      return [...page.querySelectorAll("[id]")].map((one) => one.id);
    };
    const [one, other] = [await ids("graph"), await ids("flowchart")];
    expect(one.length).toBeGreaterThan(0);
    expect(one.filter((id) => other.includes(id))).toEqual([]);
    expect(await ids("graph")).toEqual(one);
  });

  it("does not take a drawing inside a drawing for the other look", async () => {
    const { html } = await finished(
      mermaid("architecture"),
      drawnBy(
        () =>
          '<svg viewBox="0 0 100 50"><g><svg viewBox="0 0 8 8"><path d="M0 0"></path></svg></g><circle r="1"></circle></svg>',
      ),
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    const looks = [...page.querySelectorAll("figure.diagram > svg")];
    expect(looks.map((one) => one.getAttribute("data-theme"))).toEqual(["light", "dark"]);
    for (const one of looks) {
      expect(one.getAttribute("viewBox")).toBe("0 0 100 50");
      expect(one.querySelectorAll("svg")).toHaveLength(1);
    }
  });

  it("says when a diagram could not be drawn, and it still reads, as code", async () => {
    const { html, notDrawn } = await finished(
      mermaid("graph &lt;"),
      drawnBy(() => null),
    );
    expect(notDrawn).toBe(1);
    expect(html).toBe('<figure class="code"><pre><code>graph &lt;</code></pre></figure>');
    expect(checkHtml(html)).toEqual([]);
  });

  it("does not take half a diagram: both themes or none", async () => {
    const { notDrawn } = await finished(
      mermaid("graph"),
      drawnBy((dark) => (dark ? null : DRAWING(false))),
    );
    expect(notDrawn).toBe(1);
  });

  it("takes the diagram language off a fence left as code, and keeps its words", async () => {
    for (const tongue of ["mermaid", "mmd"]) {
      const { html, notDrawn } = await finished(
        `<figure class="code"><pre><code class="language-${tongue}">graph TD; A--&gt;B</code></pre></figure>`,
        drawnBy(DRAWING),
      );
      expect(html, tongue).toBe(
        '<figure class="code"><pre><code>graph TD; A--&gt;B</code></pre></figure>',
      );
      expect(notDrawn, tongue).toBe(0);
      expect(checkHtml(html), tongue).toEqual([]);
    }
  });

  it("does not count a fence left as code among the diagrams not drawn", async () => {
    const left = '<figure class="code"><pre><code class="language-mermaid">a</code></pre></figure>';
    const { notDrawn } = await finished(
      left + mermaid("graph"),
      drawnBy(() => null),
    );
    expect(notDrawn).toBe(1);
  });

  it("leaves the code of any other language with its class", async () => {
    const { html } = await finished(
      '<figure class="code"><pre><code class="language-nope">x</code></pre></figure>',
    );
    expect(html).toContain('class="language-nope"');
  });

  it("leaves nothing behind in the window", async () => {
    await finished(mermaid("graph"), drawnBy(DRAWING));
    expect(document.body.children).toHaveLength(0);
  });

  it("does not leave a page half done when a drawing throws", async () => {
    await expect(
      finished(mermaid("graph"), () => Promise.reject(new Error(NOT_DRAWN))),
    ).rejects.toThrow(NOT_DRAWN);
    expect(document.body.children).toHaveLength(0);
  });
});

const CODE = (language: string, source: string) =>
  `<figure class="code"><pre><code class="language-${language}">${source}</code></pre></figure>`;
const plugged = (svg: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect x="1" y="2" width="3" height="4"></rect><text x="1" y="1">${svg}</text></svg>`;
const looksOf =
  (light: string | null, dark: string | null = light) =>
  () =>
    light && dark ? { light, dark } : null;

describe("a plugin's block in a document finished to travel", () => {
  it("is a figure with both looks, flattened and named apart, where the sandboxed iframe goes after", async () => {
    const { html, notDrawn } = await finished(
      CODE("charts", "a=1") + CODE("charts", "a=2"),
      drawnBy(() => null),
      looksOf(plugged("Hola")),
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    expect(notDrawn).toBe(0);
    const figures = page.querySelectorAll("figure.diagram");
    expect(figures).toHaveLength(2);
    expect(page.querySelector("figure.code")).toBeNull();
    for (const figure of figures) {
      const looks = [...figure.querySelectorAll(":scope > svg")];
      expect(looks.map((one) => one.getAttribute("data-theme"))).toEqual(["light", "dark"]);
      expect(figure.textContent).toContain("Hola");
    }
    expect(document.querySelector("iframe")).toBeNull();
    expect(document.body.children).toHaveLength(0);
    expect(checkHtml(html)).toEqual([]);
  });

  it("asks what each fence is by its language and its words", async () => {
    const asked: { language: string; source: string }[] = [];
    await finished(
      CODE("charts", "a &lt; b") + CODE("rust", "fn a() {}"),
      drawnBy(DRAWING),
      ({ language, source }) => {
        asked.push({ language, source });
        return undefined;
      },
    );
    expect(asked).toEqual([
      { language: "charts", source: "a < b" },
      { language: "rust", source: "fn a() {}" },
    ]);
  });

  it("leaves as code, and counts, a fence whose plugin was asked and gave no look", async () => {
    const { html, notDrawn } = await finished(CODE("charts", "a=1"), drawnBy(DRAWING), () => null);
    expect(notDrawn).toBe(1);
    expect(html).toContain("a=1");
    expect(html).not.toContain("<svg");
    expect(checkHtml(html)).toEqual([]);
  });

  it("leaves as code, and counts, a fence with one look that holds no drawing", async () => {
    const { html, notDrawn } = await finished(CODE("charts", "a=1"), drawnBy(DRAWING), () => ({
      light: plugged("x"),
      dark: "<p>no</p>",
    }));
    expect(notDrawn).toBe(1);
    expect(html).toContain("a=1");
    expect(html).not.toContain("<svg");
  });

  it("leaves as code and does not count a fence no plugin here draws", async () => {
    const { html, notDrawn } = await finished(
      CODE("charts", "a=1"),
      drawnBy(DRAWING),
      () => undefined,
    );
    expect(notDrawn).toBe(0);
    expect(html).toContain("a=1");
    expect(html).toContain("language-charts");
  });

  it("takes the diagram language off a mermaid fence left as code by a silent plugin too", async () => {
    const { html, notDrawn } = await finished(
      CODE("mermaid", "graph TD"),
      drawnBy(DRAWING),
      () => null,
    );
    expect(notDrawn).toBe(1);
    expect(html).not.toContain("language-mermaid");
    expect(html).toContain("graph TD");
    expect(checkHtml(html)).toEqual([]);
  });

  it("shares the diagrams the window draws and the blocks a plugin draws in one page", async () => {
    const { html, notDrawn } = await finished(
      mermaid("graph") + CODE("charts", "a=1") + CODE("rust", "fn a() {}"),
      drawnBy(DRAWING),
      (one) =>
        one.language === "charts" ? { light: plugged("a"), dark: plugged("b") } : undefined,
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    expect(notDrawn).toBe(0);
    expect(page.querySelectorAll("figure.diagram")).toHaveLength(2);
    expect(page.querySelectorAll("figure.code")).toHaveLength(1);
    const ids = [...page.querySelectorAll("[id]")].map((one) => one.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(checkHtml(html)).toEqual([]);
  });

  it("names the drawings of two blocks that say the same apart", async () => {
    const clipped = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><clipPath id="c"><rect width="4" height="4"></rect></clipPath><rect style="clip-path:url(#c)" width="9" height="9"></rect></svg>`;
    const { html } = await finished(
      CODE("charts", "same") + CODE("charts", "same"),
      drawnBy(DRAWING),
      () => ({ light: clipped, dark: clipped }),
    );
    const page = new DOMParser().parseFromString(html, "text/html");
    const ids = [...page.querySelectorAll("[id]")].map((one) => one.id);
    expect(ids.length).toBeGreaterThan(0);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it("never lets out what a plugin's drawing holds that runs or reaches out", async () => {
    const hostile = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 100 50" onload="alert(1)"><script>alert(1)</script><style>rect{fill:url(https://evil.example/x)}</style><defs><g id="s"><rect width="1" height="1"></rect></g></defs><use href="#s"></use><use xlink:href="https://evil.example/a.svg#x"></use><image href="https://evil.example/a.png" width="9" height="9"></image><image xlink:href="data:image/png;base64,AAAA"></image><foreignObject width="9" height="9"><div onclick="alert(1)"><img src="https://evil.example/p.png"><iframe src="https://evil.example"></iframe></div></foreignObject><rect onclick="alert(1)" onmouseover="alert(1)" width="2" height="2"></rect><text>visible</text></svg>`;
    const { html, notDrawn } = await finished(CODE("charts", "a=1"), drawnBy(DRAWING), () => ({
      light: hostile,
      dark: hostile,
    }));
    expect(notDrawn).toBe(0);
    expect(html).toContain("visible");
    for (const gone of [
      "<script",
      "alert",
      "onload",
      "onclick",
      "onmouseover",
      "<image",
      "<use",
      "foreignObject",
      "foreignobject",
      "<style",
      "<iframe",
      "<img",
      "evil.example",
      "href",
    ]) {
      expect(html, gone).not.toContain(gone);
    }
    expect(checkHtml(html)).toEqual([]);
  });

  it("does not run what a plugin's drawing holds while it is laid out", async () => {
    (globalThis as { ran?: boolean }).ran = false;
    const trap = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><script>parent.ran=true</script><image href="x" onerror="parent.ran=true"></image><rect onload="parent.ran=true" width="1" height="1"></rect></svg>`;
    await finished(CODE("charts", "a"), drawnBy(DRAWING), () => ({ light: trap, dark: trap }));
    expect((globalThis as { ran?: boolean }).ran).toBe(false);
  });

  it("leaves a document with no fence alone and asks no plugin", async () => {
    const asked = vi.fn(() => undefined);
    const { html, notDrawn } = await finished("<p>hola</p>", drawnBy(DRAWING), asked);
    expect(asked).not.toHaveBeenCalled();
    expect(notDrawn).toBe(0);
    expect(html).toBe("<p>hola</p>");
  });
});

describe("a drawing flattened", () => {
  const placed = (svg: string) => {
    document.body.innerHTML = svg;
    return document.body.querySelector("svg") as SVGSVGElement;
  };

  it("keeps its shapes and its words, and nothing a reader cannot use", () => {
    const flat = flattened(placed(DRAWING(false)), "p") ?? "";
    for (const gone of [
      "<style",
      "class=",
      "style=",
      "data-id",
      "foreignObject",
      "filter",
      "feDropShadow",
      "<a ",
      "xlink",
    ]) {
      expect(flat).not.toContain(gone);
    }
    for (const kept of [
      "<rect",
      "<tspan",
      "Hola",
      "<circle",
      'viewBox="0 0 100 50"',
      "<text>y</text>",
    ]) {
      expect(flat).toContain(kept);
    }
  });

  it("drops the markers nothing uses and renames those it keeps", () => {
    document.head.innerHTML = "<style>path{marker-end:url(#a)}</style>";
    const flat = flattened(placed(DRAWING(false)), "p") ?? "";
    expect(flat).not.toContain("unused");
    expect(flat).toContain('<marker id="p-0"');
    expect(flat).toContain('marker-end="url(#p-0)"');
    expect(flat).not.toContain('id="a"');
  });

  it("gives its size from what it was drawn on, not from the page's style", () => {
    const flat = flattened(
      placed('<svg viewBox="0 0 120.4 60.6" style="max-width:9px"><path d="M0 0"></path></svg>'),
      "p",
    );
    expect(flat).toContain('width="120"');
    expect(flat).toContain('height="61"');
  });
});
