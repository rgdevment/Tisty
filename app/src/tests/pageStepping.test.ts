import { afterEach, describe, expect, it, vi } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const PLAIN = "# T\n\nabc\n";
const PLAIN_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-8"><span data-src="5-8">abc</span></p>';
const SPACED_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-9"><span data-src="5-8">abc</span></p>';
const CODE = "# T\n\ntexto y W`codigo`\n";
const CODE_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-22"><span data-src="5-14">texto y W</span><code data-src="14-22" contenteditable="false">codigo</code></p>';
const CODE_SPACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-23"><span data-src="5-14">texto y W</span><code data-src="14-22" contenteditable="false">codigo</code></p>';
const TWO =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-10"><span data-src="5-9">abcd</span></p>';
const EMPHASISED = "# T\n\nuno *dos*\n";
const EMPHASISED_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-14"><span data-src="5-9">uno </span><em><span data-src="10-13">dos</span></em></p>';
const EMPHASISED_MORE =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-15"><span data-src="5-9">uno </span><em><span data-src="10-14">doss</span></em></p>';
const AFTER_MARK =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-15"><span data-src="5-9">uno </span><em><span data-src="10-13">dos</span></em><span data-src="14-15">x</span></p>';
const TAGGED = "# T\n\nuno <u>dos</u>\n";
const TAGGED_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-19"><span data-src="5-19">uno dos</span></p>';
const TAGGED_MORE =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><p data-at="5-20"><span data-src="5-20">uno dosx</span></p>';
const LISTED = "# T\n\n- a\n";
const LISTED_PLACED =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><ul data-at="5-8"><li data-at="5-8"><span data-src="7-8">a</span></li></ul>';
const LISTED_MORE =
  '<h1 data-at="0-3"><span data-src="2-3">T</span></h1><ul data-at="5-9"><li data-at="5-9"><span data-src="7-9">ab</span></li></ul>';

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const opened = (body: string, placed: string) => {
  let text = body;
  document.body.innerHTML = `<article class="page">${placed}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  writing.drawn();
  return () => text;
};

const redrawn = (placed: string) => {
  const page = document.querySelector(".page");
  if (!page) return;
  page.innerHTML = placed;
  const line = page.querySelector("p");
  if (line?.lastElementChild?.matches("code")) line.append(document.createTextNode(""));
  writing?.drawn();
};

const asked = (inputType: string, data: string) => {
  const event = new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true });
  const reaches = [document.getSelection()?.getRangeAt(0)];
  Object.defineProperty(event, "getTargetRanges", { value: () => reaches });
  document.querySelector(".page")?.dispatchEvent(event);
};

const pressed = (key: string) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
  document.dispatchEvent(event);
  return event;
};

const modify = () => {
  const stub = vi.fn();
  Object.defineProperty(document.getSelection(), "modify", { value: stub, configurable: true });
  return stub;
};

const typed = (body: string, placed: string, end: number, data: string) => {
  const text = opened(body, placed);
  writing?.placeAt(end);
  asked("insertText", data);
  return text;
};

describe("a side arrow pressed before the drawing of the last key lands", () => {
  it("steps over a space typed after inline code, for a letter typed before the drawing", () => {
    const text = typed(CODE, CODE_PLACED, 22, " ");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\ntexto y W`codigo`X \n");
    redrawn(CODE_SPACED);
  });

  it("steps over a space typed after inline code, for a letter typed after the drawing", () => {
    const text = typed(CODE, CODE_PLACED, 22, " ");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    redrawn(CODE_SPACED);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\ntexto y W`codigo`X \n");
  });

  it("steps back and forth over two letters", () => {
    const text = typed(PLAIN, PLAIN_PLACED, 8, "d");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowRight").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\nabcXd\n");
    redrawn(TWO);
  });

  it("steps over a letter inside an emphasised word", () => {
    const text = typed(EMPHASISED, EMPHASISED_PLACED, 13, "s");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\nuno *dosXs*\n");
    redrawn(EMPHASISED_MORE);
  });

  it("takes no step over a mark in the words, and takes it once the page is drawn", () => {
    const step = modify();
    typed(EMPHASISED, EMPHASISED_PLACED, 14, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    redrawn(AFTER_MARK);
    expect(step).toHaveBeenCalledTimes(1);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("takes no step over a tag in the words, and takes it once the page is drawn", () => {
    const step = modify();
    typed(TAGGED, TAGGED_PLACED, 19, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    redrawn(TAGGED_MORE);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("takes no step over the opening of a line in the words, and takes it once drawn", () => {
    const step = modify();
    typed(LISTED, LISTED_PLACED, 8, "b");
    pressed("ArrowLeft");
    pressed("ArrowLeft");
    expect(step).not.toHaveBeenCalled();
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    redrawn(LISTED_MORE);
    expect(step).toHaveBeenCalledTimes(1);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("drops a step that waits when another key wrote meanwhile", () => {
    const step = modify();
    const text = typed(TAGGED, TAGGED_PLACED, 19, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "y");
    expect(text()).not.toBe("# T\n\nuno <u>dos</u>x\n");
    redrawn(TAGGED_MORE);
    expect(step).not.toHaveBeenCalled();
  });

  it("is left to the browser when no drawing is on its way", () => {
    typed(PLAIN, PLAIN_PLACED, 8, " ");
    redrawn(SPACED_PLACED);
    expect(pressed("ArrowRight").defaultPrevented).toBe(false);
  });
});
