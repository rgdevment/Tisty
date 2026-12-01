import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { barred } from "../../src/edit/barring";
import { calloutActed, calloutAt } from "../../src/edit/calling";
import { pensAt, wrapped } from "../../src/edit/formatting";
import { type Hosted, hosted } from "../../src/edit/hosted";
import { lively } from "../../src/edit/living";
import { GRAMMAR } from "../../src/edit/pairing";
import { marksShown, visual } from "../../src/edit/seeing";

let opened: EditorView[] = [];

afterEach(() => {
  for (const one of opened) one.destroy();
  opened = [];
  document.body.innerHTML = "";
});

const HOST: Hosted = {
  say: (word) => word,
  tableEditNear: () => Promise.reject(new Error("no table here")),
  fromHtml: () => Promise.resolve(""),
  fromText: () => Promise.resolve(null),
};

const viewOf = (doc: string, anchor = 0, head = anchor, plain = true) => {
  const parent = document.createElement("div");
  document.body.append(parent);
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc,
      selection: { anchor, head },
      extensions: [GRAMMAR, hosted.of(HOST), visual, ...(plain ? lively : [marksShown])],
    }),
  });
  opened.push(view);
  return view;
};

const inside = (doc: string, word: string) => {
  const from = doc.indexOf(word);
  return viewOf(doc, from, from + word.length);
};

describe("taking the highlight off with an empty close", () => {
  it("clears a yellow highlight under a selection", () => {
    const view = inside("a ==word== b", "word");
    wrapped(view, "==", "");
    expect(view.state.doc.toString()).toBe("a word b");
  });

  it("clears a coloured highlight, tail included", () => {
    const view = inside("a ==word=={pink} b", "word");
    wrapped(view, "==", "");
    expect(view.state.doc.toString()).toBe("a word b");
  });

  it("clears the highlight under a cursor", () => {
    const view = viewOf("a ==word=={green} b", 6);
    wrapped(view, "==", "");
    expect(view.state.doc.toString()).toBe("a word b");
  });

  it("clears every highlight the selection touches", () => {
    const doc = "==one== and ==two=={blue} and ==three=={pink}";
    const view = viewOf(doc, 3, doc.indexOf("two") + 2);
    wrapped(view, "==", "");
    expect(view.state.doc.toString()).toBe("one and two and ==three=={pink}");
  });

  it("changes nothing when no highlight is touched", () => {
    const view = inside("plain ==word== text", "plain");
    wrapped(view, "==", "");
    expect(view.state.doc.toString()).toBe("plain ==word== text");
    const cursor = viewOf("plain text", 2);
    wrapped(cursor, "==", "");
    expect(cursor.state.doc.toString()).toBe("plain text");
  });
});

describe("the colours of the highlights a selection touches", () => {
  it("gives yellow for a plain highlight and the name for a coloured one", () => {
    expect(pensAt(inside("a ==word== b", "word").state)).toEqual(["yellow"]);
    expect(pensAt(inside("a ==word=={pink} b", "word").state)).toEqual(["pink"]);
  });

  it("gives each colour once, in order", () => {
    const doc = "==a=={green} ==b=={pink} ==c=={green}";
    expect(pensAt(viewOf(doc, 0, doc.length).state)).toEqual(["green", "pink"]);
  });

  it("gives nothing outside a highlight", () => {
    expect(pensAt(viewOf("a ==word== b", 0).state)).toEqual([]);
  });

  it("reads no highlight in runs of three equal signs", () => {
    expect(pensAt(viewOf("a === b === c", 0, 13).state)).toEqual([]);
  });

  it("reads the highlight under a cursor", () => {
    expect(pensAt(viewOf("a ==word=={blue} b", 6).state)).toEqual(["blue"]);
  });
});

const NOTE = "intro\n\n> [!NOTE]\n> hello there\n\nafter\n";
const HELLO = NOTE.indexOf("hello") + 2;

describe("the callout under the cursor", () => {
  it("is found with its kind and the lines it spans", () => {
    const view = viewOf(NOTE, HELLO);
    const at = calloutAt(view.state);
    expect(at?.kind).toBe("note");
    expect(view.state.sliceDoc(at?.from, at?.to)).toBe("> [!NOTE]\n> hello there");
  });

  it("is found with the cursor on the marker line", () => {
    const view = viewOf(NOTE, NOTE.indexOf("[!NOTE]") + 2);
    expect(calloutAt(view.state)?.kind).toBe("note");
  });

  it("is not found in a plain quote, a plain paragraph or an idea", () => {
    expect(calloutAt(viewOf("> a quote\n", 4).state)).toBeNull();
    expect(calloutAt(viewOf(NOTE, 1).state)).toBeNull();
    expect(calloutAt(viewOf("> [!IDEA]\n> x\n", 14).state)).toBeNull();
  });
});

describe("a callout acted on from the editor", () => {
  it("changes its kind and keeps the cursor at its start", () => {
    const view = viewOf(NOTE, HELLO);
    expect(calloutActed(view, "warning")).toBe(true);
    expect(view.state.doc.toString()).toBe("intro\n\n> [!WARNING]\n> hello there\n\nafter\n");
    expect(view.state.selection.main.head).toBe(7);
  });

  it("does nothing when it already has that kind", () => {
    const view = viewOf(NOTE, HELLO);
    expect(calloutActed(view, "note")).toBe(false);
    expect(view.state.doc.toString()).toBe(NOTE);
  });

  it("takes the callout off and leaves its text", () => {
    const view = viewOf(NOTE, HELLO);
    expect(calloutActed(view, "unquote")).toBe(true);
    expect(view.state.doc.toString()).toBe("intro\n\nhello there\n\nafter\n");
  });

  it("deletes it with the blank line after it", () => {
    const view = viewOf(NOTE, HELLO);
    expect(calloutActed(view, "drop")).toBe(true);
    expect(view.state.doc.toString()).toBe("intro\n\nafter\n");
  });

  it("deletes a callout that ends the document", () => {
    const view = viewOf("intro\n\n> [!TIP]\n> x", 18);
    expect(calloutActed(view, "drop")).toBe(true);
    expect(view.state.doc.toString()).toBe("intro\n\n");
  });

  it("does nothing outside a callout", () => {
    const view = viewOf(NOTE, 1);
    expect(calloutActed(view, "drop")).toBe(false);
    expect(view.state.doc.toString()).toBe(NOTE);
  });
});

const barOf = (doc: string, at: number, plain = true) => {
  const view = viewOf(doc, at, at, plain);
  const made = barred(view);
  document.body.append(made.bar);
  const group = made.bar.querySelector<HTMLElement>(".cm-bar-callouts");
  const checked = () =>
    [...(group?.querySelectorAll<HTMLElement>('[role="menuitemradio"]') ?? [])]
      .filter((item) => item.getAttribute("aria-checked") === "true")
      .map((item) => item.dataset.act);
  return { view, group, checked, follow: () => made.follow(view), bar: made.bar };
};

describe("the callout group in the block menu of the bar", () => {
  it("is hidden outside a callout and shown inside one", () => {
    const one = barOf(NOTE, 1);
    expect(one.group?.hidden).toBe(true);
    one.view.dispatch({ selection: { anchor: HELLO } });
    one.follow();
    expect(one.group?.hidden).toBe(false);
    one.view.dispatch({ selection: { anchor: 1 } });
    one.follow();
    expect(one.group?.hidden).toBe(true);
  });

  it("marks the kind the callout has", () => {
    const one = barOf(NOTE, HELLO);
    expect(one.checked()).toEqual(["note"]);
    calloutActed(one.view, "caution");
    one.follow();
    expect(one.checked()).toEqual(["caution"]);
  });

  it("offers every kind, the unquote and the drop", () => {
    const one = barOf(NOTE, HELLO);
    const acts = [...(one.group?.querySelectorAll<HTMLElement>("[data-act]") ?? [])].map(
      (item) => item.dataset.act,
    );
    expect(acts).toEqual(["note", "tip", "important", "warning", "caution", "unquote", "drop"]);
  });

  it("acts on the callout when an item is pressed", () => {
    const one = barOf(NOTE, HELLO);
    one.group?.querySelector<HTMLElement>('[data-act="tip"]')?.click();
    expect(one.view.state.doc.toString()).toContain("> [!TIP]");
  });
});

describe("the highlight buttons of the bar", () => {
  const pensOf = (bar: HTMLElement) =>
    [...bar.querySelectorAll<HTMLElement>(".cm-bar-pen")]
      .filter((one) => !one.classList.contains("cm-pen-none"))
      .map((one) => one.parentElement as HTMLElement);

  it("show the unpen button only inside a highlight and mark the only colour present", () => {
    const doc = "plain ==word=={pink} end";
    const one = barOf(doc, 1);
    const unpen = one.bar.querySelector<HTMLElement>(".cm-bar-unpen");
    expect(unpen?.hidden).toBe(true);
    expect(pensOf(one.bar).map((pen) => pen.getAttribute("aria-pressed"))).toEqual([
      "false",
      "false",
      "false",
      "false",
    ]);
    one.view.dispatch({ selection: { anchor: doc.indexOf("word") + 1 } });
    one.follow();
    expect(unpen?.hidden).toBe(false);
    expect(pensOf(one.bar).map((pen) => pen.getAttribute("aria-pressed"))).toEqual([
      "false",
      "false",
      "false",
      "true",
    ]);
  });

  it("press none of the colours when the selection holds two", () => {
    const doc = "==a=={green} ==b=={pink}";
    const one = barOf(doc, 0);
    one.view.dispatch({ selection: { anchor: 0, head: doc.length } });
    one.follow();
    expect(pensOf(one.bar).every((pen) => pen.getAttribute("aria-pressed") === "false")).toBe(true);
    expect(one.bar.querySelector<HTMLElement>(".cm-bar-unpen")?.hidden).toBe(false);
  });

  it("clear the highlight when the unpen button is pressed", () => {
    const doc = "plain ==word=={pink} end";
    const one = barOf(doc, doc.indexOf("word") + 1);
    one.follow();
    one.bar.querySelector<HTMLElement>(".cm-bar-unpen")?.click();
    expect(one.view.state.doc.toString()).toBe("plain word end");
  });
});

describe("the label of a callout in the editor", () => {
  it("opens the menu of the bar and puts the cursor in the callout when pressed", () => {
    const one = barOf(NOTE, 1, false);
    const label = one.view.dom.querySelector<HTMLElement>(".cm-callout-said");
    expect(label).not.toBeNull();
    const menu = one.bar.querySelector<HTMLElement>(".cm-bar-menu");
    expect(menu?.hidden).toBe(true);
    label?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    expect(calloutAt(one.view.state)?.kind).toBe("note");
    expect(menu?.hidden).toBe(false);
  });

  it("is no button on an idea", () => {
    const one = barOf("> [!IDEA]\n> x\n", 1);
    const label = one.view.dom.querySelector<HTMLElement>(".cm-callout-said");
    expect(label?.getAttribute("role")).not.toBe("button");
  });
});

describe("a callout written with colons", () => {
  const DOC = "uno\n\n:::tip\n\nconsejo dentro\n\n:::\n\ndos";
  const INSIDE = DOC.indexOf("dentro") + 2;

  it("is found with its kind and the lines it spans", () => {
    expect(calloutAt(viewOf(DOC, INSIDE).state)).toEqual({ from: 5, to: 32, kind: "tip" });
  });

  it.each([
    ["warning", "uno\n\n:::warning\n\nconsejo dentro\n\n:::\n\ndos"],
    ["unquote", "uno\n\nconsejo dentro\n\ndos"],
    ["drop", "uno\n\ndos"],
  ] as const)("acts with %s", (act, expected) => {
    const view = viewOf(DOC, INSIDE);
    expect(calloutActed(view, act)).toBe(true);
    expect(view.state.doc.toString()).toBe(expected);
  });

  it("is not found in a fold or an idea", () => {
    const fold = "uno\n\n:::details Título\n\ncontenido\n\n:::\n\ndos";
    const idea = "uno\n\n:::idea\n\ncontenido\n\n:::\n\ndos";
    expect(calloutAt(viewOf(fold, fold.indexOf("contenido") + 2).state)).toBeNull();
    expect(calloutAt(viewOf(idea, idea.indexOf("contenido") + 2).state)).toBeNull();
  });

  it("shows the group of the bar with its kind marked", () => {
    const one = barOf(DOC, INSIDE);
    expect(one.group?.hidden).toBe(false);
    expect(one.checked()).toEqual(["tip"]);
    one.view.dispatch({ selection: { anchor: 1 } });
    one.follow();
    expect(one.group?.hidden).toBe(true);
  });

  it("opens the menu when its label is pressed", () => {
    const one = barOf(DOC, 1, false);
    const label = one.view.dom.querySelector<HTMLElement>(".cm-callout-said");
    expect(label).not.toBeNull();
    const menu = one.bar.querySelector<HTMLElement>(".cm-bar-menu");
    expect(menu?.hidden).toBe(true);
    label?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    expect(calloutAt(one.view.state)?.kind).toBe("tip");
    expect(menu?.hidden).toBe(false);
  });
});

describe("the block menu of the bar inside and outside a callout", () => {
  const kindsOf = (bar: HTMLElement) =>
    [...(bar.querySelector(".cm-bar-menu")?.children ?? [])].filter((one) =>
      one.classList.contains("cm-bar-item"),
    ) as HTMLElement[];

  it.each([
    ["a quoted callout", "uno\n\n> [!NOTE]\n> texto\n\ndos", "texto"],
    ["a colon callout", "uno\n\n:::tip\n\nconsejo\n\n:::\n\ndos", "consejo"],
  ])("hides the kinds of block and shows only the callout group in %s", (_, doc, word) => {
    const one = barOf(doc, doc.indexOf(word) + 2);
    const kinds = kindsOf(one.bar);
    expect(kinds.length).toBeGreaterThan(0);
    expect(kinds.every((item) => item.hidden)).toBe(true);
    expect(one.group?.hidden).toBe(false);
  });

  it("shows the kinds of block and hides the callout group outside a callout", () => {
    const doc = "uno\n\n> [!NOTE]\n> texto\n\ndos";
    const one = barOf(doc, doc.indexOf("texto") + 2);
    one.view.dispatch({ selection: { anchor: doc.indexOf("dos") + 1 } });
    one.follow();
    const kinds = kindsOf(one.bar);
    expect(kinds.every((item) => !item.hidden)).toBe(true);
    expect(one.group?.hidden).toBe(true);
    expect(barOf("uno\n\ndos", 1).group?.hidden).toBe(true);
  });
});

describe("a quote inside a colon callout", () => {
  const DOC = "uno\n\n:::tip\n\n> una cita\n\n> [!NOTE]\n> aviso\n\n:::\n\ndos";

  it("belongs to the colon callout when it is a plain quote", () => {
    expect(calloutAt(viewOf(DOC, DOC.indexOf("una cita") + 2).state)?.kind).toBe("tip");
  });

  it("keeps its own kind when it is a callout itself", () => {
    expect(calloutAt(viewOf(DOC, DOC.indexOf("aviso") + 2).state)?.kind).toBe("note");
  });
});
