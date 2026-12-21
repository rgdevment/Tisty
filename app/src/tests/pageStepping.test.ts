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

const LINES = "# T\n\nabc\n\nxyz\n";
const linesOf = (first: string, second = "xyz") => {
  const end = 5 + first.length;
  const next = end + 2;
  const last = next + second.length;
  return (
    '<h1 data-at="0-3"><span data-src="2-3">T</span></h1>' +
    `<p data-at="5-${end}"><span data-src="5-${end}">${first}</span></p>` +
    `<p data-at="${next}-${last}"><span data-src="${next}-${last}">${second}</span></p>`
  );
};

// The browser's own step to the next line, which jsdom has no layout to take.
const lineDown = () => {
  const step = modify();
  step.mockImplementation(() => {
    const line = document.querySelectorAll(".page > p")[1]?.querySelector("span")?.firstChild;
    if (line) document.getSelection()?.collapse(line, 0);
  });
  return step;
};

const redrawn = async (placed: string) => {
  // The page asks for its drawing first, and takes what waited once the one that lands is painted.
  await vi.advanceTimersByTimeAsync(1);
  const page = document.querySelector(".page");
  if (!page) return;
  page.innerHTML = placed;
  const line = page.querySelector("p");
  if (line?.lastElementChild?.matches("code")) line.append(document.createTextNode(""));
  writing?.drawn();
  await vi.advanceTimersByTimeAsync(60);
};

const asked = (inputType: string, data: string) => {
  const event = new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true });
  const reaches = [document.getSelection()?.getRangeAt(0)];
  Object.defineProperty(event, "getTargetRanges", { value: () => reaches });
  document.querySelector(".page")?.dispatchEvent(event);
};

const pressed = (key: string, held: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...held });
  document.querySelector(".page")?.dispatchEvent(event);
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
  it("steps over a space typed after inline code, for a letter typed before the drawing", async () => {
    const text = typed(CODE, CODE_PLACED, 22, " ");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\ntexto y W`codigo`X \n");
    await redrawn(CODE_SPACED);
  });

  it("steps over a space typed after inline code, for a letter typed after the drawing", async () => {
    const text = typed(CODE, CODE_PLACED, 22, " ");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    await redrawn(CODE_SPACED);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\ntexto y W`codigo`X \n");
  });

  it("steps back and forth over two letters", async () => {
    const text = typed(PLAIN, PLAIN_PLACED, 8, "d");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(pressed("ArrowRight").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\nabcXd\n");
    await redrawn(TWO);
  });

  it("steps over a letter inside an emphasised word", async () => {
    const text = typed(EMPHASISED, EMPHASISED_PLACED, 13, "s");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "X");
    expect(text()).toBe("# T\n\nuno *dosXs*\n");
    await redrawn(EMPHASISED_MORE);
  });

  it("takes no step over a mark in the words, and takes it once the page is drawn", async () => {
    const step = modify();
    typed(EMPHASISED, EMPHASISED_PLACED, 14, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    await redrawn(AFTER_MARK);
    expect(step).toHaveBeenCalledTimes(1);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("takes no step over a tag in the words, and takes it once the page is drawn", async () => {
    const step = modify();
    typed(TAGGED, TAGGED_PLACED, 19, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    await redrawn(TAGGED_MORE);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("takes no step over the opening of a line in the words, and takes it once drawn", async () => {
    const step = modify();
    typed(LISTED, LISTED_PLACED, 8, "b");
    pressed("ArrowLeft");
    pressed("ArrowLeft");
    expect(step).not.toHaveBeenCalled();
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    await redrawn(LISTED_MORE);
    expect(step).toHaveBeenCalledTimes(1);
    expect(step).toHaveBeenCalledWith("move", "left", "character");
  });

  it("keeps a letter behind a step that waits, and writes it where the step leads", async () => {
    const step = modify();
    const text = typed(TAGGED, TAGGED_PLACED, 19, "x");
    expect(pressed("ArrowLeft").defaultPrevented).toBe(true);
    asked("insertText", "y");
    expect(text()).toBe("# T\n\nuno <u>dos</u>x\n");
    await redrawn(TAGGED_MORE);
    expect(step).toHaveBeenCalledTimes(1);
    expect(text()).toContain("y");
  });

  it("is left to the browser when no drawing is on its way", async () => {
    typed(PLAIN, PLAIN_PLACED, 8, " ");
    await redrawn(SPACED_PLACED);
    expect(pressed("ArrowRight").defaultPrevented).toBe(false);
  });
});

describe("an arrow to the line below pressed before the drawing of the last key lands", () => {
  const behindOne = () => {
    const step = lineDown();
    const text = typed(LINES, linesOf("abc"), 8, "d");
    expect(pressed("ArrowDown").defaultPrevented).toBe(true);
    expect(step).not.toHaveBeenCalled();
    return { step, text };
  };

  it("waits for the drawing with every letter behind it, and writes them in the line it leads to", async () => {
    const { step, text } = behindOne();
    for (const letter of "123") {
      expect(pressed(letter).defaultPrevented).toBe(true);
      expect(text()).toBe("# T\n\nabcd\n\nxyz\n");
    }
    await redrawn(linesOf("abcd"));
    expect(step).toHaveBeenCalledTimes(1);
    expect(step).toHaveBeenCalledWith("move", "forward", "line");
    expect(text()).toBe("# T\n\nabcd\n\n123xyz\n");
  });

  it("takes a delete and an Enter behind it in the order they were pressed", async () => {
    const { text } = behindOne();
    for (const key of ["1", "2", "Backspace", "Enter", "3"])
      expect(pressed(key).defaultPrevented).toBe(true);
    await redrawn(linesOf("abcd"));
    expect(text()).toBe("# T\n\nabcd\n\n1\n\n3xyz\n");
  });

  it("takes a second arrow only once the page shows the letters typed after the first", async () => {
    const { step, text } = behindOne();
    pressed("1");
    pressed("ArrowDown");
    pressed("2");
    await redrawn(linesOf("abcd"));
    expect(step).toHaveBeenCalledTimes(1);
    expect(text()).toBe("# T\n\nabcd\n\n1xyz\n");
    await redrawn(linesOf("abcd", "1xyz"));
    expect(step).toHaveBeenCalledTimes(2);
    expect(text()).toBe("# T\n\nabcd\n\n21xyz\n");
  });

  it("writes what waits where the caret stood, and drops the arrow, when the person clicks elsewhere", async () => {
    const { step, text } = behindOne();
    pressed("1");
    document
      .querySelector("h1")
      ?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    expect(text()).toBe("# T\n\nabcd1\n\nxyz\n");
    await redrawn(linesOf("abcd1"));
    expect(step).not.toHaveBeenCalled();
  });

  it("leaves out of what it writes then a letter already taken back", () => {
    const { text } = behindOne();
    for (const key of ["Backspace", "1", "2", "Backspace"]) pressed(key);
    document
      .querySelector("h1")
      ?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    expect(text()).toBe("# T\n\nabcd1\n\nxyz\n");
  });

  it("writes what waits before the page is closed", () => {
    const { text } = behindOne();
    pressed("1");
    writing?.stop();
    expect(text()).toBe("# T\n\nabcd1\n\nxyz\n");
  });

  it("goes on the page as shown when no drawing comes, with the letters behind it", () => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
    try {
      const { step, text } = behindOne();
      pressed("1");
      vi.advanceTimersByTime(3900);
      expect(text()).toBe("# T\n\nabcd\n\nxyz\n");
      vi.advanceTimersByTime(200);
      expect(text()).toBe("# T\n\nabcd\n\n1xyz\n");
      expect(step).toHaveBeenCalledTimes(1);
    } finally {
      vi.useFakeTimers({ shouldAdvanceTime: true });
    }
  });

  it("never leaves the caret still for good when no drawing comes and no letter follows it", () => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
    try {
      const { step } = behindOne();
      pressed("ArrowDown");
      vi.advanceTimersByTime(3900);
      expect(step).not.toHaveBeenCalled();
      vi.advanceTimersByTime(200);
      expect(step).toHaveBeenCalledTimes(2);
      expect(pressed("ArrowDown").defaultPrevented).toBe(false);
    } finally {
      vi.useFakeTimers({ shouldAdvanceTime: true });
    }
  });

  it("is taken after an undo too, once the page shows it", async () => {
    const step = lineDown();
    const text = typed(LINES, linesOf("abc"), 8, "d");
    writing?.undo();
    expect(text()).toBe(LINES);
    expect(pressed("ArrowDown").defaultPrevented).toBe(true);
    pressed("1");
    await redrawn(linesOf("abc"));
    expect(step).toHaveBeenCalledTimes(1);
    expect(text()).toBe("# T\n\nabc\n\n1xyz\n");
  });

  it("is the browser's when no drawing is on its way", () => {
    lineDown();
    opened(LINES, linesOf("abc"));
    writing?.placeAt(8);
    expect(pressed("ArrowDown").defaultPrevented).toBe(false);
  });

  it("waits as well when it chooses words or goes to the edge of its line", async () => {
    for (const [key, held, asks] of [
      ["ArrowLeft", { shiftKey: true }, ["extend", "left", "character"]],
      ["ArrowUp", { shiftKey: true }, ["extend", "backward", "line"]],
      ["Home", {}, ["move", "backward", "lineboundary"]],
      ["End", { shiftKey: true }, ["extend", "forward", "lineboundary"]],
    ] as const) {
      const step = modify();
      const text = typed(LINES, linesOf("abc"), 8, "d");
      expect(pressed(key, held).defaultPrevented, key).toBe(true);
      expect(pressed("1").defaultPrevented, key).toBe(true);
      expect(text(), key).toBe("# T\n\nabcd\n\nxyz\n");
      await redrawn(linesOf("abcd"));
      expect(step, key).toHaveBeenCalledExactlyOnceWith(...asks);
      expect(text(), key).toContain("1");
      writing?.stop();
    }
  });

  it("lets whoever hears a key on the page take it, once its turn comes", async () => {
    const { text } = behindOne();
    const taken = vi.fn((event: Event) => {
      if ((event as KeyboardEvent).key === "1") event.preventDefault();
    });
    for (const key of ["1", "2"]) pressed(key);
    document.querySelector(".page")?.addEventListener("keydown", taken);
    await redrawn(linesOf("abcd"));
    expect(taken.mock.calls.map(([event]) => (event as KeyboardEvent).key)).toEqual([
      "ArrowDown",
      "1",
      "2",
    ]);
    expect(text()).toBe("# T\n\nabcd\n\n2xyz\n");
  });

  it("goes first, on the page as shown, when a key that cannot wait comes behind it", () => {
    for (const [key, held] of [
      ["v", { ctrlKey: true }],
      ["Dead", {}],
      ["Process", { keyCode: 229 }],
    ] as const) {
      const { step, text } = behindOne();
      pressed("1");
      expect(step, key).not.toHaveBeenCalled();
      pressed(key, held);
      expect(step, key).toHaveBeenCalledExactlyOnceWith("move", "forward", "line");
      expect(text(), key).toBe("# T\n\nabcd\n\n1xyz\n");
      writing?.stop();
    }
  });
});
