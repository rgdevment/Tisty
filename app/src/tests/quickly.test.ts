import { formatButtons, penLit } from "tisty-editor/edit";
import { describe, expect, it, vi } from "vitest";
import { picked, quickly } from "../ui/quickly";

vi.mock("../glyphs", () => ({ markup: () => '<path d="M1 1"/>' }));

// The page's own document has no selection in the test window, so the window's document stands in.
const page = (html: string): Document => {
  document.body.innerHTML = `<article class="page">${html}</article>`;
  return document;
};

const choose = (drawn: Document, node: Node, from: number, to: number) => {
  const range = drawn.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  const chosen = drawn.getSelection();
  chosen?.removeAllRanges();
  chosen?.addRange(range);
};

describe("words picked on the drawn page", () => {
  it("names the block, the words before them and the words themselves", () => {
    const drawn = page('<p data-at="0-20">Rina likes her walks</p>');
    const words = drawn.querySelector("p")?.firstChild as Node;
    choose(drawn, words, 11, 14);
    expect(picked(drawn)).toMatchObject({ at: [0, 20], read: "Rina likes ", said: "her" });
  });

  it("offers a picking over two blocks, named by its first, and nothing for none at all", () => {
    const drawn = page('<p data-at="0-4">Rina</p><p data-at="6-10">Toto</p>');
    const [one, two] = Array.from(drawn.querySelectorAll("p"));
    const range = drawn.createRange();
    range.setStart(one.firstChild as Node, 1);
    range.setEnd(two.firstChild as Node, 2);
    drawn.getSelection()?.removeAllRanges();
    drawn.getSelection()?.addRange(range);
    expect(picked(drawn)).toMatchObject({ at: [0, 4], read: "R" });
    drawn.getSelection()?.removeAllRanges();
    expect(picked(drawn)).toBeNull();
  });

  it("asks for a format with what was picked, and leaves the page alone when nobody can write it", async () => {
    const drawn = page('<p data-at="0-20">Rina likes her walks</p>');
    const onFormat = vi.fn();
    let writable = true;
    const brought = { buttons: formatButtons, css: "" };
    quickly(drawn, () => (writable ? { bar: brought, onFormat } : { bar: brought }));
    const bar = drawn.querySelector<HTMLElement>(".quick-bar");
    expect(bar?.hidden).toBe(true);
    choose(drawn, drawn.querySelector("p")?.firstChild as Node, 11, 14);
    drawn.dispatchEvent(new MouseEvent("mouseup"));
    await new Promise((done) => setTimeout(done, 0));
    expect(bar?.hidden).toBe(false);
    bar?.querySelector<HTMLButtonElement>("button")?.click();
    expect(onFormat).toHaveBeenCalledWith(
      expect.objectContaining({ said: "her", read: "Rina likes ", open: "**", close: "**" }),
    );
    expect(bar?.hidden).toBe(true);
    writable = false;
    choose(drawn, drawn.querySelector("p")?.firstChild as Node, 0, 4);
    drawn.dispatchEvent(new MouseEvent("mouseup"));
    await new Promise((done) => setTimeout(done, 0));
    expect(bar?.hidden).toBe(true);
  });

  it("puts no bar on a page that only reads, and still keeps the browser's menu away", async () => {
    const drawn = page('<p data-at="0-20">Rina likes her walks</p>');
    quickly(drawn, () => ({}));
    expect(drawn.querySelector(".quick-bar")).toBeNull();
    choose(drawn, drawn.querySelector("p")?.firstChild as Node, 11, 14);
    drawn.dispatchEvent(new MouseEvent("mouseup"));
    await new Promise((done) => setTimeout(done, 0));
    drawn.dispatchEvent(new Event("selectionchange"));
    expect(drawn.querySelector(".quick-bar")).toBeNull();
    const asked = new MouseEvent("contextmenu", { bubbles: true, cancelable: true });
    drawn.querySelector("p")?.dispatchEvent(asked);
    expect(asked.defaultPrevented).toBe(true);
  });

  it("hands a right click to the window, saying whether it fell on a block being written", () => {
    const drawn = page('<p data-at="0-4">Rina</p><div class="editing"><span>x</span></div>');
    const onMenu = vi.fn();
    quickly(drawn, () => ({ onMenu }));
    const asked = new MouseEvent("contextmenu", {
      bubbles: true,
      cancelable: true,
      clientX: 5,
      clientY: 6,
    });
    drawn.querySelector("p")?.dispatchEvent(asked);
    expect(asked.defaultPrevented).toBe(true);
    expect(onMenu).toHaveBeenLastCalledWith(
      expect.objectContaining({
        x: 5,
        y: 6,
        writing: false,
        block: expect.objectContaining({ at: [0, 4] }),
      }),
    );
    drawn
      .querySelector(".editing span")
      ?.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true }));
    expect(onMenu).toHaveBeenLastCalledWith(
      expect.objectContaining({ writing: true, block: null }),
    );
  });
});

describe("the bar over words that are highlighted", () => {
  const shown = async (html: string, pick: (drawn: Document) => void) => {
    const drawn = page(html);
    quickly(drawn, () => ({
      bar: { buttons: formatButtons, css: "", lit: penLit },
      onFormat: vi.fn(),
    }));
    pick(drawn);
    drawn.dispatchEvent(new MouseEvent("mouseup"));
    await new Promise((done) => setTimeout(done, 0));
    const bar = drawn.querySelector<HTMLElement>(".quick-bar") as HTMLElement;
    const pens = [...bar.querySelectorAll<HTMLElement>(".cm-bar-pen:not(.cm-pen-none)")].map(
      (one) => (one.parentElement as HTMLElement).getAttribute("aria-pressed"),
    );
    return { bar, pens, unpen: bar.querySelector<HTMLElement>(".cm-bar-unpen") as HTMLElement };
  };

  const HTML = '<p data-at="0-30">Una <mark data-pen="green">frase verde</mark> y otra</p>';
  const inMark = (drawn: Document) =>
    choose(drawn, drawn.querySelector("mark")?.firstChild as Node, 0, 5);
  const outside = (drawn: Document) =>
    choose(drawn, drawn.querySelector("p")?.firstChild as Node, 0, 3);

  it("presses the green button and shows the unpen button over a green mark", async () => {
    const one = await shown(HTML, inMark);
    expect(one.bar.hidden).toBe(false);
    expect(one.pens).toEqual(["false", "true", "false", "false"]);
    expect(one.unpen.hidden).toBe(false);
  });

  it("hides the unpen button and presses nothing outside a mark", async () => {
    const one = await shown(HTML, outside);
    expect(one.bar.hidden).toBe(false);
    expect(one.pens).toEqual(["false", "false", "false", "false"]);
    expect(one.unpen.hidden).toBe(true);
  });

  it("reads a mark with no colour as yellow", async () => {
    const one = await shown('<p data-at="0-20">Una <mark>frase</mark> y</p>', (drawn) =>
      choose(drawn, drawn.querySelector("mark")?.firstChild as Node, 0, 3),
    );
    expect(one.pens).toEqual(["true", "false", "false", "false"]);
  });

  it("presses no colour when the selection holds two", async () => {
    const one = await shown(
      '<p data-at="0-40"><mark data-pen="green">uno</mark> y <mark data-pen="pink">dos</mark></p>',
      (drawn) => {
        const [a, b] = Array.from(drawn.querySelectorAll("mark"));
        const range = drawn.createRange();
        range.setStart(a.firstChild as Node, 0);
        range.setEnd(b.firstChild as Node, 3);
        drawn.getSelection()?.removeAllRanges();
        drawn.getSelection()?.addRange(range);
      },
    );
    expect(one.pens).toEqual(["false", "false", "false", "false"]);
    expect(one.unpen.hidden).toBe(false);
  });

  it("asks for the empty close when the unpen button is pressed", async () => {
    const drawn = page(HTML);
    const onFormat = vi.fn();
    quickly(drawn, () => ({ bar: { buttons: formatButtons, css: "", lit: penLit }, onFormat }));
    inMark(drawn);
    drawn.dispatchEvent(new MouseEvent("mouseup"));
    await new Promise((done) => setTimeout(done, 0));
    drawn.querySelector<HTMLElement>(".cm-bar-unpen")?.click();
    expect(onFormat).toHaveBeenCalledWith(expect.objectContaining({ open: "==", close: "" }));
  });
});
