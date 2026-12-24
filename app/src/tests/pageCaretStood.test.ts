import { afterEach, describe, expect, it, vi } from "vitest";
import { type PlacedNear, summed } from "../placing";
import { type Hands, type PageWriting, writtenOn } from "../ui/pageWriting";

const TITLE = '<h1 data-at="0-6"><span data-src="2-6">Hola</span></h1>';
const lineOf = (said: string, tag = "p") =>
  `<${tag} data-at="8-${8 + said.length}"><span data-src="8-${8 + said.length}">${said}</span></${tag}>`;

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const sheet = () => document.querySelector(".page") as HTMLElement;
const words = () => document.querySelector('[data-src^="8-"]')?.firstChild as Text;

const asked = (data: string) =>
  sheet().dispatchEvent(
    new InputEvent("beforeinput", {
      inputType: "insertText",
      data,
      bubbles: true,
      cancelable: true,
    }),
  );

const opened = (near: Hands["near"]) => {
  let text = "# Hola\n\nQu tal\n";
  document.body.innerHTML = `<article class="page">${TITLE}${lineOf("Qu tal")}</article>`;
  writing = writtenOn(document, {
    aside: () => () => {},
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near,
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  document.getSelection()?.collapse(words(), 0);
  asked("X");
  return () => text;
};

// A press on the words still drawn from before the letter, right after «Qu».
const clicked = () => {
  words().parentElement?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  document.getSelection()?.collapse(words(), 2);
  document.dispatchEvent(new Event("selectionchange"));
};

describe("a caret put by a press while a drawing is on its way", () => {
  it("stays by its words when the block it stands in is drawn as another one", async () => {
    let answer: (one: PlacedNear) => void = () => {};
    const near = vi.fn(
      () =>
        new Promise<PlacedNear>((done) => {
          answer = done;
        }),
    );
    const text = opened(near as unknown as Hands["near"]);
    await vi.waitFor(() => expect(near).toHaveBeenCalledTimes(1));
    clicked();
    const html = lineOf("XQu tal", "blockquote");
    const sum = summed([0, 6]);
    answer({ count: 2, sum, from: 1, to: 2, html, heads: null, whole: false });
    await vi.waitFor(() => expect(document.querySelector("blockquote")).not.toBeNull());
    await vi.advanceTimersByTimeAsync(1);
    asked("Z");
    expect(text()).toBe("# Hola\n\nXQuZ tal\n");
  });

  it("stays by its words when the whole sheet is written anew", async () => {
    const text = opened(() => Promise.reject(new Error("no core here")));
    await vi.advanceTimersByTimeAsync(1);
    clicked();
    sheet().innerHTML = `${TITLE}${lineOf("XQu tal")}`;
    writing?.drawn();
    asked("Z");
    expect(text()).toBe("# Hola\n\nXQuZ tal\n");
  });
});
