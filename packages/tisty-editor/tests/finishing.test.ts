import { checkHtml } from "@tisty/contracts";
import { afterEach, describe, expect, it } from "vitest";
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
