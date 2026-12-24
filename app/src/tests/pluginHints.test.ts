import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { inTheRepo } from "./repo";

const SCRIPT = readFileSync(inTheRepo("app/src-tauri/src/plugin_hints.js"), "utf8");

type Win = Window & typeof globalThis;

const framed = (origin = "null") => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  const win = frame.contentWindow as unknown as Win;
  const self = new Proxy(win, {
    get: (of, name) => (name === "origin" ? origin : Reflect.get(of, name)),
  });
  new Function("self", SCRIPT)(self);
  return win;
};

const HOSTILE = [
  '<link rel="preconnect" href="http://a.example/">',
  '<LINK rel=dns-prefetch href="//a.example">',
  "<link/rel=preconnect href=//a.example>",
  '<link\nrel="preconnect" href="//a.example">',
  '<meta http-equiv="x-dns-prefetch-control" content="on">',
  '<base href="//a.example/">',
  '<svg><foreignObject><div><link rel="preconnect" href="//a.example"></div></foreignObject></svg>',
  '<math><mtext><table><mglyph><style><link rel="preconnect" href="//a.example"></table></math>',
];
const hints = (win: Win) => win.document.querySelectorAll("body link, body meta, body base").length;

const ways: Record<string, (win: Win, said: string) => void> = {
  innerHTML: ({ document: page }, said) => {
    page.body.innerHTML = said;
  },
  outerHTML: ({ document: page }, said) => {
    const one = page.createElement("p");
    page.body.append(one);
    one.outerHTML = said;
  },
  insertAdjacentHTML: ({ document: page }, said) => page.body.insertAdjacentHTML("beforeend", said),
  createContextualFragment: ({ document: page }, said) => {
    const range = page.createRange();
    range.selectNodeContents(page.body);
    page.body.append(range.createContextualFragment(said));
  },
  DOMParser: (win, said) => {
    const read = new win.DOMParser().parseFromString(said, "text/html");
    for (const one of [...read.head.childNodes, ...read.body.childNodes])
      win.document.body.append(win.document.importNode(one, true));
  },
  write: ({ document: page }, said) => page.write(said),
};

afterEach(() => {
  document.body.innerHTML = "";
});

describe("the words a plugin's frame writes where a hint asks no rule", () => {
  it.each(Object.entries(ways))("carry no hint through %s", (_, writes) => {
    for (const said of HOSTILE) {
      const win = framed();
      writes(win, said);
      expect(hints(win), said).toBe(0);
    }
  });

  it("would carry one without the script", () => {
    const win = framed("http://tauri.localhost");
    win.document.body.innerHTML = HOSTILE[0];
    expect(hints(win)).toBe(1);
  });

  it("keep everything else as it was written", () => {
    const win = framed();
    const drawn =
      '<svg viewBox="0 0 9 9"><metadata>a</metadata><linearGradient id="a"></linearGradient><text>a &lt; b</text></svg>';
    win.document.body.innerHTML = drawn;
    expect(win.document.body.innerHTML).toBe(drawn);
    expect(win.document.querySelector("linearGradient")?.namespaceURI).toBe(
      "http://www.w3.org/2000/svg",
    );
    win.document.body.innerHTML = null as unknown as string;
    expect(win.document.body.innerHTML).toBe("");
  });
});
