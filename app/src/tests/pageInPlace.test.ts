import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import "tisty-diagrams/read";
import { t } from "../locales";
import { BLOCK_PRESSED } from "../plugins/blocks";
import { DOUBLE_MS, mathBars, type Reaching, wired } from "../ui/dressing";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

vi.mock("mermaid", () => ({
  default: {
    initialize: () => {},
    render: async (_: string, source: string) => ({
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><text>${source}</text></svg>`,
    }),
  },
}));

type Call = { cmd: string; args: Record<string, unknown> };

const core = vi.hoisted(() => ({
  calls: [] as Call[],
  refuse: false,
  held: null as Promise<void> | null,
  opens: new Map<Element, () => void>(),
  changed: [] as [Element, string][],
}));

const FENCE = /```(math|mermaid|chart)\n([\s\S]*?)```\n/g;

const fences = (text: string, held: string, language?: string) =>
  Array.from(text.matchAll(FENCE))
    .filter((one) =>
      language
        ? one[1] === language
        : held === "formula"
          ? one[1] === "math"
          : one[1] === "mermaid",
    )
    .map((one) => ({ at: one.index ?? 0, end: (one.index ?? 0) + one[0].length, body: one[2] }));

const asRead = (now: string) => (now ? `${now.replace(/\r/g, "").split("\n").join("\n")}\n` : "");

// The core in a few lines: the fence a place names, and its words swapped while they still say what was opened.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown> = {}) => {
    core.calls.push({ cmd, args });
    const found = fences(
      String(args.text ?? ""),
      String(args.held),
      args.language as string | undefined,
    );
    const nth = found[Number(args.nth)];
    if (cmd === "piece_in_place") {
      const one = found.find((it) => it.at === args.at) ?? nth;
      return (core.held ?? Promise.resolve()).then(() => (one ? one.body : null));
    }
    // As `still_sought`: where it stood and still saying the same, or in its turn when no other says it.
    const alike = found.filter((it) => it.body === args.was);
    const inTurn = alike.length === 1 && nth?.body === args.was ? nth : undefined;
    const one = alike.find((it) => it.at === args.at) ?? inTurn;
    if (cmd === "piece_put_back") {
      if (core.refuse || !one) return Promise.resolve(null);
      const text = String(args.text);
      const tongue = args.language ?? (args.held === "formula" ? "math" : "mermaid");
      const head = text.slice(0, one.at);
      const tail = text.slice(one.end);
      const put = `${head}\`\`\`${tongue}\n${asRead(String(args.now))}\`\`\`\n${tail}`;
      return (core.held ?? Promise.resolve()).then(() => put);
    }
    if (cmd === "formula_drawn") return Promise.resolve(`<math><mi>${args.source}</mi></math>`);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => `http://asset.localhost/${path}`,
}));

vi.mock("../plugins/blocks", async (original) => ({
  ...(await original<typeof import("../plugins/blocks")>()),
  blockOpens: (one: Element) => core.opens.get(one),
  blockChanged: (one: Element, now: string) => core.changed.push([one, now]),
}));

const FORMULA = "# T\n\n```math\nx^2\n```\n\nFin\n";
const DIAGRAM = "# T\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\nFin\n";

// The page as the core draws it: the heading, a top block per fence, and the paragraph after.
const sheetOf = (body: string, drawn: "formula" | "diagram") => {
  const blocks = Array.from(body.matchAll(FENCE), (one) => {
    const span = `${one.index}-${(one.index ?? 0) + one[0].length}`;
    return drawn === "formula"
      ? `<div class="math" data-at="${span}"><math><mi>x</mi></math></div>`
      : `<figure class="diagram drawn" data-at="${span}"><div class="diagram-sheet"><svg viewBox="0 0 10 10"><text>A</text></svg></div><div class="diagram-bar"><button type="button" data-asked="diagram"></button></div></figure>`;
  });
  const fin = body.indexOf("Fin");
  const span = `${fin}-${fin + 3}`;
  return (
    `<h1 data-at="0-3"><span data-src="2-3">T</span></h1>${blocks.join("")}` +
    `<p data-at="${span}"><span data-src="${span}">Fin</span></p>`
  );
};

let writing: PageWriting | null = null;
let said: string[] = [];
let late: [string, string][] = [];
let lost: string[] = [];
let aside: string[] = [];
let text = "";

const open = (body: string, drawn: "formula" | "diagram" = "formula", html?: string) => {
  writing?.stop();
  said = [];
  late = [];
  lost = [];
  aside = [];
  text = body;
  document.body.innerHTML = `<article class="page" tabindex="0">${html ?? sheetOf(body, drawn)}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
      said.push(next);
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
    late: (was, next) => late.push([was, next]),
    lost: (notice) => lost.push(notice),
    aside: () => (words) => void aside.push(words),
  });
  return writing;
};

const flush = () => vi.advanceTimersByTimeAsync(10);

const press = (on: Element | null | undefined, detail = 1, kind = "click") =>
  on?.dispatchEvent(new MouseEvent(kind, { bubbles: true, cancelable: true, button: 0, detail }));

const key = (on: Element | null, name: string, more: KeyboardEventInit = {}) =>
  on?.dispatchEvent(
    new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true, ...more }),
  );

const area = () => document.querySelector<HTMLTextAreaElement>(".in-place textarea");
const sheet = () => document.querySelector<HTMLElement>(".page");
const formula = () => document.querySelector("div.math");
const figure = () => document.querySelector("figure.diagram");

const typeInto = (more: string) => {
  const one = area();
  if (!one) throw new Error("no textarea open");
  one.value += more;
  one.dispatchEvent(new Event("input", { bubbles: true }));
};

const asked = (inputType: string, data: string | null = null) =>
  sheet()?.dispatchEvent(
    new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true }),
  );

const opened = async () => {
  press(formula()?.querySelector("math"));
  await flush();
};

const calls = (cmd: string) => core.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  core.calls.length = 0;
  core.refuse = false;
  core.held = null;
  core.opens.clear();
  core.changed.length = 0;
});

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

describe("writing a formula in its place on the page", () => {
  it("opens the fence source in a textarea right after the block when the formula is clicked", async () => {
    open(FORMULA);
    await opened();

    expect(area()?.value).toBe("x^2");
    expect(formula()?.nextElementSibling?.classList.contains("in-place")).toBe(true);
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceFormula"));
    expect(calls("piece_in_place")).toHaveLength(1);
    expect(calls("piece_in_place")[0].args).toMatchObject({ held: "formula", at: 5, nth: 0 });
  });

  it("keeps several lines of the source and rows to hold them", async () => {
    open("# T\n\n```math\na\nb\nc\n```\n\nFin\n");
    await opened();

    expect(area()?.value).toBe("a\nb\nc");
    expect(area()?.rows).toBe(3);
  });

  it("writes a change once on Escape, with the body the core returns, and leaves the block chosen", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).toBeNull();
    expect(formula()?.classList.contains("chosen-block")).toBe(true);
    expect(document.activeElement).toBe(sheet());
    expect(calls("piece_put_back")[0].args).toMatchObject({
      held: "formula",
      was: "x^2\n",
      now: "x^2+1",
    });
  });

  it("uses the body already made while the words rested, without asking the core again", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    await vi.advanceTimersByTimeAsync(250);
    expect(calls("piece_put_back")).toHaveLength(1);
    expect(calls("formula_drawn").slice(-1)[0]?.args).toEqual({ source: "x^2+1" });
    expect(formula()?.querySelector("mi")?.textContent).toBe("x^2+1");

    key(area(), "Escape");
    await flush();

    expect(calls("piece_put_back")).toHaveLength(1);
    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
  });

  it("writes nothing and adds no undo step when Escape comes with the words as they were", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([]);
    expect(calls("piece_put_back")).toEqual([]);
    expect(formula()?.classList.contains("chosen-block")).toBe(true);
    asked("historyUndo");
    expect(said).toEqual([]);
    expect(text).toBe(FORMULA);
  });

  it("writes nothing when the words are typed and then taken back to what they were", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    const one = area();
    if (one) one.value = "x^2";
    key(one, "Escape");
    await flush();

    expect(said).toEqual([]);
  });

  it("takes an in-place edit back with undo in one step, and again with redo", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    typeInto("+2");
    key(area(), "Escape");
    await flush();
    const edited = FORMULA.replace("x^2", "x^2+1+2");
    expect(said).toEqual([edited]);

    asked("historyUndo");
    expect(text).toBe(FORMULA);
    asked("historyRedo");
    expect(text).toBe(edited);
  });

  it("never saves the piece to disk, since the page's own words carry the change", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "Escape");
    await flush();

    expect(core.calls.map((one) => one.cmd)).not.toContain("piece_save");
    expect(core.calls.map((one) => one.cmd)).not.toContain("view_piece");
  });

  it("keeps the textarea open and marked invalid when the core would not write the words", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    core.refuse = true;
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([]);
    expect(area()).not.toBeNull();
    expect(area()?.getAttribute("aria-invalid")).toBe("true");
    expect(formula()?.nextElementSibling).toBe(area()?.parentElement);
  });

  it("writes the words and closes without choosing when focus goes elsewhere on the page", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    sheet()?.focus();
    area()?.dispatchEvent(new FocusEvent("blur"));
    await vi.advanceTimersByTimeAsync(10);

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).toBeNull();
    expect(formula()?.classList.contains("chosen-block")).toBe(false);
  });

  it("keeps the words open when the whole window loses focus", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    vi.spyOn(document, "hasFocus").mockReturnValue(false);
    area()?.dispatchEvent(new FocusEvent("blur"));
    await vi.advanceTimersByTimeAsync(10);

    expect(area()).not.toBeNull();
    expect(said).toEqual([]);
  });

  it("hands over each write once, when one was waiting its turn as the page stops", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    let answers = () => {};
    core.held = new Promise<void>((done) => (answers = done));
    key(area(), "s", { ctrlKey: true });
    typeInto("+2");
    key(area(), "s", { ctrlKey: true });
    own.stop();
    answers();
    core.held = null;
    await flush();

    const [first, both] = ["x^2+1", "x^2+1+2"].map((now) => FORMULA.replace("x^2", now));
    expect(late).toEqual([
      [FORMULA, first],
      [first, both],
    ]);
  });

  it("hands over a ready draft when the page stops, as any other", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    await vi.advanceTimersByTimeAsync(250);
    own.stop();

    expect(late).toEqual([[FORMULA, FORMULA.replace("x^2", "x^2+1")]]);
    expect(said).toEqual([]);
    expect(area()).toBeNull();
  });

  it.each(["still open", "just left with Escape"])(
    "hands over a draft that was not made ready when the page stops, %s",
    async (how) => {
      const own = open(FORMULA);
      await opened();
      typeInto("+1");
      if (how !== "still open") key(area(), "Escape");
      own.stop();
      expect(area()).toBeNull();
      await flush();

      expect(said).toEqual([]);
      expect(late).toEqual([[FORMULA, FORMULA.replace("x^2", "x^2+1")]]);
      expect(lost).toEqual([]);
      expect(area()).toBeNull();
    },
  );

  it("puts the words in the page as Tisty closes, with the field still open", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    const handed = own.fieldHanded();
    await flush();

    expect(await handed).toBe(true);
    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()?.value).toBe("x^2+1");
  });

  it("says the words found no place as Tisty closes", async () => {
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    core.refuse = true;
    const handed = own.fieldHanded();
    await flush();

    expect(await handed).toBe(false);
    expect(said).toEqual([]);
  });

  it("has nothing to put in the page when no field is open", async () => {
    expect(await open(FORMULA).fieldHanded()).toBe(true);
    expect(said).toEqual([]);
  });

  it("says nothing when the page stops over a field left as it was", async () => {
    const own = open(FORMULA);
    await opened();
    own.stop();
    await flush();

    expect(said).toEqual([]);
    expect(late).toEqual([]);
    expect(lost).toEqual([]);
  });

  it("opens with Enter when exactly that formula is chosen", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();

    key(sheet(), "Enter");
    await flush();
    expect(area()?.value).toBe("x^2");
  });

  // The formula chosen and asked for with Enter, its words still on their way.
  const askedFor = async (body: string, held: Promise<void> | null = null) => {
    const own = open(body);
    await opened();
    key(area(), "Escape");
    await flush();
    core.held = held;
    key(sheet(), "Enter");
    expect(area()).toBeNull();
    return own;
  };

  it("keeps what is typed while it opens for its field, whatever happens meanwhile", async () => {
    for (const meanwhile of [
      () => window.dispatchEvent(new Event("blur")),
      () => press(document.querySelector("h1"), 1, "mousedown"),
      () => key(sheet(), "Dead"),
      () => key(sheet(), "s", { ctrlKey: true }),
    ]) {
      await askedFor(FORMULA);
      for (const letter of "+1") key(sheet(), letter);
      meanwhile();
      await flush();
      expect(area()?.value).toBe("x^2+1");
      expect(text).toBe(FORMULA);
    }
  });

  it("keeps what is typed while it opens for its field when a drawing lands first", async () => {
    let answered: () => void = () => {};
    await askedFor(FORMULA, new Promise((done) => (answered = done)));
    for (const letter of "+1") key(sheet(), letter);
    writing?.drawn();
    await vi.advanceTimersByTimeAsync(100);
    expect(text).toBe(FORMULA);
    answered();
    await flush();
    expect(area()?.value).toBe("x^2+1");
    expect(text).toBe(FORMULA);
  });

  it("keeps the keys that wait on the page while its words are put back", async () => {
    const step = vi.fn(() => {
      const line = document.querySelector("p span")?.firstChild;
      if (line) document.getSelection()?.collapse(line, 0);
    });
    Object.defineProperty(document.getSelection(), "modify", { value: step, configurable: true });
    const own = open(FORMULA);
    await opened();
    typeInto("+1");
    let answered: () => void = () => {};
    core.held = new Promise((done) => (answered = done));
    key(area(), "Escape");
    press(document.querySelector("p"), 1, "mousedown");
    press(document.querySelector("p"));
    own.placeAt(text.indexOf("Fin") + 3);
    asked("insertText", "d");
    for (const one of ["Home", "1", "2"]) key(sheet(), one);
    expect(text).toBe(FORMULA.replace("Fin", "Find"));
    answered();
    await flush();
    expect(text).toContain("x^2+1");
    // The drawing asked for before they were put back lands first, and the one of the words there are now after it.
    for (const span of ["24-27", "24-28"]) {
      const drawn = sheet();
      if (drawn) drawn.innerHTML = sheetOf(text, "formula").replace(/24-27/g, span);
      own.drawn();
      await vi.advanceTimersByTimeAsync(100);
    }
    expect(step).toHaveBeenCalledTimes(1);
    expect(text).toBe("# T\n\n```math\nx^2+1\n```\n\n12Find\n");
  });

  it("writes what is typed while it opens beside it when the page closes first", async () => {
    const own = await askedFor(FORMULA);
    for (const letter of "ab") key(sheet(), letter);
    own.stop();
    expect(text).toContain("ab");
  });

  it("takes an arrow pressed while it opens in its field, in its turn", async () => {
    for (const [keys, words] of [
      [["+", "1", "ArrowLeft", "2"], "ab\nx^2+21"],
      [["Home", "2"], "ab\n2x^2"],
      [["ArrowUp", "2"], "ab2\nx^2"],
      [["ArrowUp", "ArrowUp", "2"], "2ab\nx^2"],
      [["ArrowUp", "ArrowDown", "2"], "ab\nx^22"],
      [["ArrowUp", "ArrowLeft", "End", "ArrowRight", "2"], "ab\n2x^2"],
    ] as const) {
      await askedFor("# T\n\n```math\nab\nx^2\n```\n\nFin\n");
      for (const one of keys) key(sheet(), one);
      await flush();
      expect(area()?.value, keys.join(" ")).toBe(words);
    }
  });

  it("never leaves the caret inside a letter when a step to another line falls in one", async () => {
    await askedFor("# T\n\n```math\n😀😀\na\n```\n\nFin\n");
    for (const one of ["ArrowUp", "x"]) key(sheet(), one);
    await flush();
    expect(area()?.value).toBe("x😀😀\na");
  });

  it("types over the words an arrow pressed with Shift chose while it opens", async () => {
    await askedFor(FORMULA);
    for (let n = 0; n < 2; n++) key(sheet(), "ArrowLeft", { shiftKey: true });
    key(sheet(), "y");
    await flush();
    expect(area()?.value).toBe("xy");
  });

  it("takes back a whole letter with a Backspace pressed while it opens", async () => {
    await askedFor("# T\n\n```math\nx😀\n```\n\nFin\n");
    key(sheet(), "Backspace");
    await flush();
    expect(area()?.value).toBe("x");
  });

  it("does not open on Shift+Enter or Ctrl+Enter with the formula chosen", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();

    key(sheet(), "Enter", { shiftKey: true });
    key(sheet(), "Enter", { ctrlKey: true });
    await flush();

    expect(area()).toBeNull();
  });

  it("does not open on Enter when the formula is not the chosen block", async () => {
    open(FORMULA);
    key(sheet(), "Enter");
    await flush();

    expect(area()).toBeNull();
  });

  it("keeps the draft when the open formula is clicked again", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    press(formula()?.querySelector("math"));
    await flush();

    expect(area()?.value).toBe("x^2+1");
    expect(document.querySelectorAll(".in-place")).toHaveLength(1);
    expect(calls("piece_in_place")).toHaveLength(1);
  });

  it("keeps the words on Ctrl+S without closing, and writes them once", async () => {
    open(FORMULA);
    await opened();
    typeInto("+1");
    key(area(), "s", { ctrlKey: true });
    await flush();

    expect(said).toEqual([FORMULA.replace("x^2", "x^2+1")]);
    expect(area()).not.toBeNull();
    key(area(), "Escape");
    await flush();
    expect(said).toHaveLength(1);
  });

  it("puts two spaces in with Tab and keeps the keys of the textarea away from the page", async () => {
    open(FORMULA);
    await opened();
    const heard: string[] = [];
    sheet()?.addEventListener("keydown", (event) => heard.push((event as KeyboardEvent).key));
    key(area(), "Tab");
    key(area(), "a");

    expect(area()?.value).toBe("x^2  ");
    expect(heard).toEqual([]);
  });

  it("opens from the code button of the formula's bar, and not in a window of its own", async () => {
    open(FORMULA);
    mathBars(document);
    const pieces: unknown[][] = [];
    const reach: Reaching = {
      body: FORMULA,
      onDoc: () => {},
      onPiece: (...args) => pieces.push(args),
    };
    wired(document, () => reach);

    press(document.querySelector('.math-bar [data-asked="code"]'));
    await flush();

    expect(area()?.value).toBe("x^2");
    expect(pieces).toEqual([]);
  });

  it("does not open from a press on another button of the formula's bar", async () => {
    open(FORMULA);
    mathBars(document);
    const other = document.createElement("button");
    other.dataset.asked = "other";
    document.querySelector(".math-bar")?.append(other);

    press(other);
    await flush();

    expect(area()).toBeNull();
  });
});

// A quote drawn around its formulas, as the core draws a fence inside one.
const quoted = (body: string) => {
  const inner = Array.from(body.matchAll(FENCE), (one) => {
    const span = `${one.index}-${(one.index ?? 0) + one[0].length}`;
    return `<div class="math" data-at="${span}"><math><mi>x</mi></math></div>`;
  });
  const fin = body.indexOf("Fin");
  return (
    `<h1 data-at="0-3"><span data-src="2-3">T</span></h1>` +
    `<blockquote data-at="5-${fin - 2}">${inner.join("")}</blockquote>` +
    `<p data-at="${fin}-${fin + 3}"><span data-src="${fin}-${fin + 3}">Fin</span></p>`
  );
};

describe("a formula inside a quote, from the keyboard", () => {
  it("opens again with Enter once Escape left its quote chosen", async () => {
    open(FORMULA, "formula", quoted(FORMULA));
    await opened();
    key(area(), "Escape");
    await flush();
    expect(document.querySelector("blockquote")?.classList.contains("chosen-block")).toBe(true);

    key(sheet(), "Enter");
    await flush();

    expect(area()?.value).toBe("x^2");
  });

  it("opens nothing with Enter when the chosen quote holds two formulas", async () => {
    const two = "# T\n\n```math\nx^2\n```\n```math\ny^2\n```\n\nFin\n";
    open(two, "formula", quoted(two));
    await opened();
    key(area(), "Escape");
    await flush();
    const before = calls("piece_in_place").length;

    key(sheet(), "Enter");
    await flush();

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toHaveLength(before);
  });
});

describe("a page left while a block opens", () => {
  it("opens nothing on the page that came after it", async () => {
    open(FORMULA);
    press(formula()?.querySelector("math"));
    open(FORMULA);
    await flush();

    expect(area()).toBeNull();
  });
});

describe("writing a diagram in its place on the page", () => {
  // The wait for a second press is measured here, so the clock moves only when the test moves it.
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
  });
  afterEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
  });

  it("opens the source after a single press once a double press can no longer come", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS - 20);
    expect(area()).toBeNull();
    await vi.advanceTimersByTimeAsync(40);

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceDiagram"));
    expect(figure()?.nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the source at once where no window draws the diagram", async () => {
    open(DIAGRAM, "diagram");
    figure()?.querySelector(".diagram-bar")?.remove();
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(0);

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
  });

  it("does not open on a double press, and the window of the diagram still hears it", async () => {
    open(DIAGRAM, "diagram");
    const heard: [number, number, string][] = [];
    const reach: Reaching = {
      body: DIAGRAM,
      onDoc: () => {},
      onDiagram: (at, nth, source) => heard.push([at, nth, source]),
    };
    wired(document, () => reach);
    const label = figure()?.querySelector("text");

    press(label, 1);
    press(label, 2);
    press(label, 2, "dblclick");
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toEqual([]);
    expect(heard).toHaveLength(1);
    expect(heard[0][0]).toBe(5);
  });

  it("writes an edited diagram on Escape and takes it back with undo", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    typeInto("\n  B --> C");
    await vi.advanceTimersByTimeAsync(250);
    expect(figure()?.getAttribute("data-theme")).toBe("light");
    key(area(), "Escape");
    await flush();

    expect(said).toEqual([DIAGRAM.replace("A --> B\n", "A --> B\n  B --> C\n")]);
    expect(figure()?.classList.contains("chosen-block")).toBe(true);
    asked("historyUndo");
    expect(text).toBe(DIAGRAM);
  });

  it("leaves the last drawing when the words being written draw nothing", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    typeInto("\n  B --> C");
    await vi.advanceTimersByTimeAsync(250);
    const drawn = figure()?.querySelector(".diagram-sheet");
    expect(drawn).not.toBeNull();
    const one = area();
    if (one) one.value = "";
    one?.dispatchEvent(new Event("input", { bubbles: true }));
    await vi.advanceTimersByTimeAsync(250);

    expect(figure()?.querySelector(".diagram-sheet")).toBe(drawn);
  });

  it("opens on Enter with the diagram chosen", async () => {
    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    key(area(), "Escape");
    await flush();

    key(sheet(), "Enter");
    await flush();

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
  });
});

describe("walking over a drawn block with the arrow keys", () => {
  const caretAt = (word: string, at: number) => {
    const span = Array.from(document.querySelectorAll("[data-src]")).find(
      (one) => one.textContent === word,
    );
    document.getSelection()?.collapse(span?.firstChild ?? null, at);
  };

  it("chooses the formula an arrow up from the paragraph below would pass over", async () => {
    open(FORMULA);
    caretAt("Fin", 0);
    key(sheet(), "ArrowUp");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(true);
  });

  it("chooses the formula an arrow down from the heading would pass over", async () => {
    open(FORMULA);
    caretAt("T", 1);
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(true);
  });

  it("goes from a chosen formula to the start of the next words with a plain arrow down", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
    expect(writing?.caretAt()).toBe(FORMULA.indexOf("Fin"));
  });

  it("goes from a chosen formula to the end of the previous words with a plain arrow up", async () => {
    open(FORMULA);
    await opened();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowUp");
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
    expect(writing?.caretAt()).toBe(3);
  });

  it("chooses the next drawn block when a chosen one is followed by another", async () => {
    open("# T\n\n```math\nx\n```\n\n```math\ny\n```\n\nFin\n");
    const blocks = document.querySelectorAll("div.math");
    press(blocks[0].querySelector("math"));
    await flush();
    key(area(), "Escape");
    await flush();
    key(sheet(), "ArrowDown");
    await vi.advanceTimersByTimeAsync(10);

    expect(blocks[0].classList.contains("chosen-block")).toBe(false);
    expect(blocks[1].classList.contains("chosen-block")).toBe(true);
  });

  it("does not take an arrow key with a modifier for a walk", async () => {
    open(FORMULA);
    caretAt("Fin", 0);
    key(sheet(), "ArrowUp", { shiftKey: true });
    await vi.advanceTimersByTimeAsync(10);

    expect(formula()?.classList.contains("chosen-block")).toBe(false);
  });
});

describe("a formula pressed while another one is open", () => {
  const TWO = "# T\n\n```math\nx\n```\n\n```math\ny\n```\n\nFin\n";

  const openFirst = async () => {
    open(TWO);
    press(document.querySelectorAll("div.math")[0].querySelector("math"));
    await flush();
    expect(area()?.value).toBe("x");
  };

  const second = () => document.querySelectorAll("div.math")[1];

  it("opens the pressed formula when the click lands on the page beside it", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(sheet());
    await flush();

    expect(area()?.value).toBe("y");
    expect(second().nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the pressed formula's fresh copy when its block was drawn anew before the click", async () => {
    await openFirst();

    const old = second();
    press(old.querySelector("math"), 1, "mousedown");
    const fresh = old.cloneNode(true) as Element;
    old.replaceWith(fresh);
    press(sheet());
    await flush();

    expect(old.isConnected).toBe(false);
    expect(area()?.value).toBe("y");
    expect(fresh.nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the pressed formula when the click lands on it", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(second().querySelector("math"));
    await flush();

    expect(area()?.value).toBe("y");
    expect(second().nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens nothing when a formula is pressed with no editor open and released on the page", async () => {
    open(TWO);

    press(second().querySelector("math"), 1, "mousedown");
    press(sheet());
    await flush();

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toHaveLength(0);
  });

  it("leaves a click made with keys to the page, not to the formula last pressed", async () => {
    await openFirst();

    press(second().querySelector("math"), 1, "mousedown");
    await flush();
    press(sheet(), 0);
    await flush();

    expect(area()?.value).not.toBe("y");
  });
});

describe("writing the code of a plugin's block in its place on the page", () => {
  const CHART = "# T\n\n```chart\na b\n```\n\nFin\n";
  const TWO =
    "# T\n\n```chart\none\n```\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\n```chart\ntwo\n```\n\nFin\n";

  const block = (span: string, more = "shows drawn", language = "chart") =>
    `<figure class="plugin-block ${more}" data-at="${span}" data-language="${language}"><iframe></iframe></figure>`;
  const spans = (body: string) =>
    Array.from(body.matchAll(FENCE), (one) => `${one.index}-${(one.index ?? 0) + one[0].length}`);
  const sheetWith = (body: string, more = "shows drawn") => {
    const fin = body.indexOf("Fin");
    const fences = Array.from(body.matchAll(FENCE), (one, nth) =>
      one[1] === "mermaid"
        ? `<figure class="diagram drawn" data-at="${spans(body)[nth]}"><div class="diagram-sheet"><svg viewBox="0 0 10 10"><text>A</text></svg></div></figure>`
        : block(spans(body)[nth], more, one[1]),
    );
    return `<h1 data-at="0-3"><span data-src="2-3">T</span></h1>${fences.join("")}<p data-at="${fin}-${fin + 3}"><span data-src="${fin}-${fin + 3}">Fin</span></p>`;
  };
  const blocks = () => Array.from(document.querySelectorAll("figure.plugin-block"));
  const shown = (body: string, more = "shows drawn") =>
    open(body, "diagram", sheetWith(body, more));

  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
  });
  afterEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
  });

  it("opens the fence in a textarea after the block, found by its language", async () => {
    shown(CHART);

    press(blocks()[0]);
    await flush();

    expect(area()?.value).toBe("a b");
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceBlock"));
    expect(blocks()[0].nextElementSibling?.classList.contains("in-place")).toBe(true);
    expect(calls("piece_in_place")).toHaveLength(1);
    expect(calls("piece_in_place")[0].args).toMatchObject({
      held: "diagram",
      language: "chart",
      at: 5,
      nth: 0,
    });
  });

  it("counts it among the blocks of its language alone, not among the diagrams between them", async () => {
    shown(TWO);

    press(blocks()[1]);
    await flush();

    expect(area()?.value).toBe("two");
    expect(calls("piece_in_place")[0].args).toMatchObject({ language: "chart", nth: 1 });
  });

  it("counts a native diagram among the diagrams alone, with no language", async () => {
    shown(TWO);

    press(document.querySelector("figure.diagram svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);

    expect(area()?.value).toBe("flowchart LR\n  A --> B");
    expect(calls("piece_in_place")[0].args).toMatchObject({ held: "diagram", nth: 0 });
    expect(calls("piece_in_place")[0].args.language).toBeUndefined();
  });

  it("opens nothing from a block that has not told what it shows", async () => {
    shown(CHART, "");

    press(blocks()[0]);
    press(blocks()[0].querySelector("iframe"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toEqual([]);
  });

  it("opens a block that shows but draws nothing, its words read as code", async () => {
    shown(CHART, "shows");

    press(blocks()[0]);
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()?.value).toBe("a b");
  });

  it("waits for a second press when its plugin has a window, and then opens the fence", async () => {
    shown(CHART);
    core.opens.set(blocks()[0], () => {});

    press(blocks()[0]);
    await vi.advanceTimersByTimeAsync(DOUBLE_MS - 20);
    expect(area()).toBeNull();
    await vi.advanceTimersByTimeAsync(40);

    expect(area()?.value).toBe("a b");
  });

  it("does not open on a double press, which is the window's", async () => {
    shown(CHART);
    core.opens.set(blocks()[0], () => {});

    press(blocks()[0], 1);
    press(blocks()[0], 2);
    press(blocks()[0], 2, "dblclick");
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()).toBeNull();
    expect(calls("piece_in_place")).toEqual([]);
  });

  it("opens at once where its plugin has no window", async () => {
    shown(CHART);

    press(blocks()[0]);
    await vi.advanceTimersByTimeAsync(0);

    expect(area()?.value).toBe("a b");
  });

  const insideTheFrame = async () => {
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");
    const frame = blocks()[0].querySelector("iframe") as HTMLIFrameElement;
    frame.tabIndex = 0;
    frame.focus();
    await flush();
    return frame;
  };
  const down = (on: Element | null, button: number) =>
    on?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button }));

  it("keeps the words open, and the keys in them, when a menu is asked for over the block's own frame", async () => {
    const frame = await insideTheFrame();
    down(frame, 2);
    await flush();

    expect(area()?.value).toBe("a bc");
    expect(document.activeElement).toBe(area());
    expect(said).toEqual([]);
  });

  it("closes and writes them once something in the block's own frame is pressed", async () => {
    const frame = await insideTheFrame();
    expect(area()).not.toBeNull();
    frame.parentElement?.dispatchEvent(new Event(BLOCK_PRESSED, { bubbles: true }));
    await flush();

    expect(area()).toBeNull();
    expect(said).toEqual([CHART.replace("a b", "a bc")]);
  });

  it("closes and writes them when the page is pressed after the block's own frame", async () => {
    await insideTheFrame();
    down(document.querySelector("h1"), 0);
    await flush();

    expect(area()).toBeNull();
    expect(said).toEqual([CHART.replace("a b", "a bc")]);
  });

  it("gives the keys back to the open words when the page takes them back with none of its parts holding them", async () => {
    const frame = await insideTheFrame();
    down(frame, 2);
    area()?.blur();
    expect(document.activeElement).toBe(document.body);
    window.dispatchEvent(new Event("focus"));
    expect(document.activeElement).toBe(area());
    expect(said).toEqual([]);

    frame.focus();
    window.dispatchEvent(new Event("focus"));
    expect(document.activeElement).toBe(frame);
  });

  it("closes and writes them when the page is pressed once a menu over the block kept them and is gone", async () => {
    const frame = await insideTheFrame();
    down(frame, 2);
    await writing?.fieldHanded();
    const focused = vi.spyOn(document, "hasFocus").mockReturnValue(false);
    document.querySelector<HTMLElement>(".page")?.focus();
    await flush();
    expect(area()?.value).toBe("a bc");

    focused.mockReturnValue(true);
    down(document.querySelector("h1"), 0);
    await flush();

    expect(area()).toBeNull();
    expect(said).toEqual([CHART.replace("a b", "a bc")]);
  });

  it("tells the block each time the words are written, as they are typed, and keeps nothing yet", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();

    typeInto("c");
    await vi.advanceTimersByTimeAsync(250);
    typeInto("d");
    await vi.advanceTimersByTimeAsync(250);

    expect(core.changed).toEqual([
      [blocks()[0], "a bc"],
      [blocks()[0], "a bcd"],
    ]);
    expect(said).toEqual([]);
  });

  it("tells the block only the words that rested, drawing once for those typed together", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();

    typeInto("c");
    typeInto("d");
    await vi.advanceTimersByTimeAsync(250);

    expect(core.changed.map(([, words]) => words)).toEqual(["a bcd"]);
  });

  it("tells no block anything while a formula is written", async () => {
    open(FORMULA);
    press(formula()?.querySelector("math"));
    await flush();
    typeInto("+1");
    await vi.advanceTimersByTimeAsync(250);

    expect(core.changed).toEqual([]);
  });

  it("tells the block its original words again when it is closed as it was, and writes nothing", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");
    const one = area() as HTMLTextAreaElement;
    one.value = "a b";
    one.dispatchEvent(new Event("input", { bubbles: true }));
    key(area(), "Escape");
    await flush();

    expect(core.changed.slice(-1)[0]).toEqual([blocks()[0], "a b\n"]);
    expect(said).toEqual([]);
    expect(calls("piece_put_back")).toEqual([]);
  });

  it("tells a formula's closing nothing when it is closed as it was", async () => {
    open(FORMULA);
    press(formula()?.querySelector("math"));
    await flush();
    key(area(), "Escape");
    await flush();

    expect(core.changed).toEqual([]);
  });

  it("writes it back with its language on Escape, in the page's own words, and undoes in one step", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");

    key(area(), "Escape");
    await flush();

    expect(said).toEqual([CHART.replace("a b", "a bc")]);
    expect(calls("piece_put_back").slice(-1)[0]?.args).toMatchObject({
      held: "diagram",
      language: "chart",
      was: "a b\n",
      now: "a bc",
    });
    expect(blocks()[0].classList.contains("chosen-block")).toBe(true);
    asked("historyUndo");
    expect(text).toBe(CHART);
  });

  it("writes the second of its language, not the first, nor a diagram's", async () => {
    shown(TWO);
    press(blocks()[1]);
    await flush();
    typeInto("!");

    key(area(), "Escape");
    await flush();

    expect(said).toEqual([TWO.replace("two", "two!")]);
    expect(calls("piece_put_back").slice(-1)[0]?.args).toMatchObject({ language: "chart", nth: 1 });
  });

  it("writes nothing when the words come back as they were", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");
    const field = area();
    if (field) field.value = "a b";
    field?.dispatchEvent(new Event("input", { bubbles: true }));

    key(area(), "Escape");
    await flush();

    expect(said).toEqual([]);
    expect(calls("piece_put_back")).toEqual([]);
  });

  it("keeps the textarea open and marked invalid when the core would not write the words", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");
    core.refuse = true;

    key(area(), "Escape");
    await flush();

    expect(area()?.getAttribute("aria-invalid")).toBe("true");
    expect(said).toEqual([]);
  });

  const fromItsWindow = async (next: string) => {
    const was = text;
    text = next;
    writing?.outside(was, next);
    await flush();
  };

  it("takes the words its window wrote while it was open and untouched, and goes on from them", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();

    await fromItsWindow(CHART.replace("a b", "from the window"));
    expect(area()?.value).toBe("from the window");

    typeInto("!");
    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();
    expect(text).toBe(CHART.replace("a b", "from the window!"));
  });

  const clashed = async (next = CHART.replace("a b", "theirs")) => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto(" mine");
    await fromItsWindow(next);
  };
  const notice = () => document.querySelector(".in-place-clash");
  const button = (label: string) =>
    Array.from(notice()?.querySelectorAll("button") ?? []).find((one) => one.textContent === label);

  it("says that both changed, and closes with Escape keeping its own words aside", async () => {
    const theirs = CHART.replace("a b", "theirs").replace("Fin", "Fin, and more");
    await clashed(theirs);
    expect(area()?.value).toBe("a b mine");
    expect(notice()?.textContent).toContain(t("inPlaceClash"));

    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();
    expect(text).toBe(theirs);
    expect(aside).toEqual([theirs.replace("theirs", "a b mine")]);
    expect(lost).toEqual([]);
    expect(core.changed[core.changed.length - 1][1]).toBe("theirs\n");
  });

  it("writes its own words over the others when the person says so, and one undo brings those back", async () => {
    await clashed();

    button(t("inPlaceMine"))?.click();
    await flush();
    expect(area()).toBeNull();
    expect(text).toBe(CHART.replace("a b", "a b mine"));
    expect(aside).toEqual([]);

    asked("historyUndo");
    expect(text).toBe(CHART.replace("a b", "theirs"));
  });

  it("keeps the keys on the page while a block just written stays chosen, though the whole of it is drawn anew", async () => {
    await clashed();
    button(t("inPlaceMine"))?.click();
    await flush();

    writing?.drawn();

    document.body.innerHTML = String(document.body.innerHTML);
    expect(document.activeElement).toBe(document.body);
    writing?.drawn();

    expect(document.activeElement).toBe(document.querySelector(".page"));
  });

  it("goes on from the others when the person lets its own go", async () => {
    await clashed();

    button(t("inPlaceTheirs"))?.click();
    await flush();
    expect(notice()).toBeNull();
    expect(area()?.value).toBe("theirs");

    typeInto("!");
    key(area(), "Escape");
    await flush();
    expect(text).toBe(CHART.replace("a b", "theirs!"));
    expect(aside).toEqual([]);
  });

  it("says nothing more once its window goes back to what it was", async () => {
    await clashed();
    await fromItsWindow(CHART);

    expect(notice()).toBeNull();
    key(area(), "Escape");
    await flush();
    expect(text).toBe(CHART.replace("a b", "a b mine"));
    expect(aside).toEqual([]);
  });

  it("keeps its own words aside when the keys go elsewhere, and when the page goes", async () => {
    await clashed();
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    sheet()?.focus();
    await flush();
    expect(area()).toBeNull();
    expect(aside).toEqual([CHART.replace("a b", "a b mine")]);

    await clashed();
    writing?.stop();
    writing = null;
    await flush();
    expect(aside).toEqual([CHART.replace("a b", "a b mine")]);
    expect(lost).toEqual([]);
  });

  it("tells whoever closes Tisty that its own words are not in the page yet", async () => {
    await clashed();

    expect(await writing?.fieldHanded()).toBe(false);
    expect(area()?.value).toBe("a b mine");
    expect(aside).toEqual([]);
  });

  it.each([
    ["with other first words", "```chart\nnew one\n```\n\n"],
    ["with the same first words", "```chart\na\n```\n\n"],
    ["with the very same words", "```chart\na b\n```\n\n"],
  ])("never takes the words of another block written above it, %s", async (_, above) => {
    shown(CHART);
    press(blocks()[0]);
    await flush();

    const next = CHART.replace("```chart", `${above}\`\`\`chart`);
    await fromItsWindow(next);
    expect(area()?.value).toBe("a b");
    key(area(), "Escape");
    await flush();
    expect(text).toBe(next);
  });

  it("tells itself from a twin below when its window writes it", async () => {
    const twins = "# T\n\n```chart\na b\n```\n\n```chart\na b\n```\n\nFin\n";
    shown(twins);
    press(blocks()[0]);
    await flush();

    await fromItsWindow(twins.replace("a b", "first"));
    expect(area()?.value).toBe("first");
  });

  it("keeps its words aside at the end of the document when its block is gone", async () => {
    await clashed("# T\n\nFin\n");
    typeInto("\n```");

    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();
    expect(aside).toEqual(["# T\n\nFin\n\n````chart\na b mine\n```\n````\n"]);
  });

  it("lets go of words that read wrong the second time they are left as they were", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    typeInto("c");
    core.refuse = true;

    key(area(), "Escape");
    await flush();
    expect(area()?.getAttribute("aria-invalid")).toBe("true");
    expect(lost).toEqual([t("inPlaceUnread")]);

    key(area(), "Escape");
    await flush();
    expect(area()).toBeNull();
    expect(aside).toEqual([`${CHART}\n\`\`\`chart\na bc\n\`\`\`\n`]);
  });

  it("opens words that read wrong again over its block drawn anew, and keeps them aside where it is gone", async () => {
    for (const anew of [true, false]) {
      shown(CHART);
      press(blocks()[0]);
      await flush();
      typeInto("c");
      core.refuse = true;

      key(area(), "Escape");
      const old = blocks()[0];
      if (anew) old.replaceWith(old.cloneNode(true));
      else old.remove();
      await flush();
      expect(area()?.value).toBe(anew ? "a bc" : undefined);
      expect(aside).toHaveLength(anew ? 0 : 1);
      core.refuse = false;
    }
    expect(aside[0]).toContain("a bc");
  });

  describe("moved past another of its kind while it is open", () => {
    const PAIR = "# T\n\n```chart\nfirst\n```\n\n```chart\nsecond\n```\n\nFin\n";
    const movedDown = async () => {
      shown(PAIR);
      press(blocks()[0]);
      await flush();
      typeInto(" mine");
      writing?.unitActed(blocks()[0], "down");
      await flush();
      expect(text.indexOf("second")).toBeLessThan(text.indexOf("first"));
    };
    // Whatever way it ends, each text that is left holds the other block's words, and mine are in one of them.
    const noneLost = () => {
      for (const one of [text, ...aside]) expect(one).toContain("second");
      expect([text, ...aside].some((one) => one.includes("first mine"))).toBe(true);
    };

    it("puts none of its words over the other's when it is left with Escape", async () => {
      await movedDown();

      key(area(), "Escape");
      await flush();
      noneLost();
    });

    it("puts none of its words over the other's when they are saved after a change from outside", async () => {
      await movedDown();
      await fromItsWindow(text.replace("Fin", "Fin, and more"));

      button(t("inPlaceMine"))?.click();
      key(area(), "Escape");
      await flush();
      noneLost();
    });
  });

  it("opens with Enter when it is the chosen block, and again after Escape", async () => {
    shown(CHART);
    press(blocks()[0]);
    await flush();
    key(area(), "Escape");
    await flush();

    key(sheet(), "Enter");
    await flush();

    expect(area()?.value).toBe("a b");
  });

  it("goes to the block pressed meanwhile, found again by its language when it is drawn anew", async () => {
    shown(TWO);
    press(blocks()[0]);
    await flush();
    expect(area()?.value).toBe("one");

    const old = blocks()[1];
    press(old, 1, "mousedown");
    const fresh = old.cloneNode(true) as Element;
    old.replaceWith(fresh);
    press(sheet());
    await flush();

    expect(old.isConnected).toBe(false);
    expect(area()?.value).toBe("two");
    expect(fresh.nextElementSibling?.classList.contains("in-place")).toBe(true);
  });

  it("opens the block pressed once, drawn anew as the one left open was written while a second press could come", async () => {
    shown(TWO);
    press(blocks()[0]);
    await flush();
    typeInto(" more");
    const old = blocks()[1];
    core.opens.set(old, () => {});

    press(old);
    await vi.advanceTimersByTimeAsync(DOUBLE_MS - 20);
    const fresh = old.cloneNode(true) as Element;
    old.replaceWith(fresh);
    expect(area()?.value).toBe("one more");
    await vi.advanceTimersByTimeAsync(40);

    expect(area()?.value).toBe("two");
    expect(fresh.nextElementSibling?.classList.contains("in-place")).toBe(true);
    expect(text).toContain("one more");
  });

  it("opens nothing on the page that came after the one pressed", async () => {
    shown(TWO);
    core.opens.set(blocks()[1], () => {});
    press(blocks()[1]);
    shown(TWO);
    await vi.advanceTimersByTimeAsync(DOUBLE_MS * 2);

    expect(area()).toBeNull();
  });

  it("writes nothing while another block's own frame is pressed, whose press the page drawn anew would lose", async () => {
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    shown(TWO);
    press(blocks()[0]);
    await flush();
    typeInto(" more");
    const other = blocks()[1];
    core.opens.set(other, () => {});
    const frame = other.querySelector("iframe") as HTMLIFrameElement;
    frame.tabIndex = 0;
    frame.focus();
    await flush();
    other.dispatchEvent(new Event(BLOCK_PRESSED, { bubbles: true }));
    await flush();
    expect(area()?.value).toBe("one more");
    expect(text).toBe(TWO);

    press(other);
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 20);

    expect(text).toContain("one more");
    expect(area()?.value).toBe("two");
  });

  it("writes the words once the keys go on from another block's frame to something else on the page", async () => {
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    shown(TWO);
    press(blocks()[1]);
    await flush();
    typeInto(" more");
    const frame = blocks()[0].querySelector("iframe") as HTMLIFrameElement;
    frame.tabIndex = 0;
    frame.focus();
    await flush();
    expect(area()?.value).toBe("two more");

    const link = document.createElement("a");
    link.href = "#there";
    document.querySelector("p")?.append(link);
    link.focus();
    await flush();

    expect(area()).toBeNull();
    expect(text).toContain("two more");
    expect(document.activeElement).toBe(link);
  });

  it("goes on as before for a formula, a diagram and a widget", async () => {
    open(FORMULA);
    press(formula()?.querySelector("math"));
    await flush();
    expect(calls("piece_in_place")[0].args.language).toBeUndefined();
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceFormula"));
    key(area(), "Escape");
    await flush();

    open(DIAGRAM, "diagram");
    press(figure()?.querySelector("svg"));
    await vi.advanceTimersByTimeAsync(DOUBLE_MS + 10);
    expect(area()?.getAttribute("aria-label")).toBe(t("inPlaceDiagram"));
    expect(calls("piece_in_place").slice(-1)[0]?.args.language).toBeUndefined();
    expect(core.changed).toEqual([]);
  });
});
