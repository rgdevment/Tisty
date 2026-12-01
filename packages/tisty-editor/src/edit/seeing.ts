import { syntaxTree } from "@codemirror/language";
import { type EditorState, Facet, type Range, StateEffect, StateField } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  ViewPlugin,
  type ViewUpdate,
  WidgetType,
} from "@codemirror/view";
import type { SyntaxNode } from "@lezer/common";
import { ideaParts, isHue, saysAny } from "tisty-sheet";
import { known, markup } from "tisty-sheet/glyphs";
import { frontLines } from "../front";
import { anchored, coded, owning, TAG_EDGE, TAG_WORD } from "./formatting";
import { hosted } from "./hosted";
import { waiting } from "./pending";

export const showMarks = StateEffect.define<boolean>();

const SHOWN = "tisty.marksShown";

// The marks stay as the person last left them, from one block and one day to the next.
const shownBefore = (): boolean => {
  try {
    return localStorage.getItem(SHOWN) === "1";
  } catch {
    return false;
  }
};

export const keepShown = (on: boolean) => {
  try {
    localStorage.setItem(SHOWN, on ? "1" : "0");
  } catch {}
};

// The Markdown view is the words as written, whatever the marks were last left as elsewhere.
export const writtenPlain = Facet.define<boolean, boolean>({ combine: (all) => all.some(Boolean) });

export const marksShown = StateField.define<boolean>({
  create: (state) => state.facet(writtenPlain) || shownBefore(),
  update: (was, done) => {
    for (const one of done.effects) if (one.is(showMarks)) return one.value;
    return was;
  },
});

// The whole document is Markdown being written, so there a format opens under the selection.
export const revealing = Facet.define<boolean, boolean>({ combine: (all) => all.some(Boolean) });

export type Span = { readonly from: number; readonly to: number };
export type Pair = { readonly open: Span; readonly shut: Span };

const HEADING = /^ATXHeading(\d)$/;
export const INLINE = new Set([
  "Emphasis",
  "StrongEmphasis",
  "InlineCode",
  "Strikethrough",
  "Link",
]);
const MARKS = new Set([
  "EmphasisMark",
  "StrikethroughMark",
  "CodeMark",
  "LinkMark",
  "URL",
  "LinkTitle",
]);
// The patterns take only these kinds, so what they catch is one of them.
type Callout = "note" | "tip" | "important" | "warning" | "caution" | "idea";

const CALLOUT = /^(\s*>\s?)(\[!(note|tip|important|warning|caution|idea)\])\s*$/i;
const IDEA = /^(\s*>\s*)(\[!(idea)\])(.*)$/i;
const HIDDEN = new Set([...MARKS, "HeaderMark", "QuoteMark", "ListMark"]);

// Whether showing every mark would change anything, wherever the caret happens to be.
export const marked = (state: EditorState): boolean => {
  if (owning().test(state.doc.toString()) || frontLines(state.doc.toString())) return true;
  let found = false;
  syntaxTree(state).iterate({
    enter: (node) => {
      if (found) return false;
      found = HIDDEN.has(node.name);
      return !found;
    },
  });
  return found;
};

class Bullet extends WidgetType {
  eq() {
    return true;
  }
  toDOM(view: EditorView) {
    const one = view.dom.ownerDocument.createElement("span");
    one.className = "cm-bullet";
    one.textContent = "•";
    return one;
  }
}

class Check extends WidgetType {
  constructor(
    readonly done: boolean,
    readonly at: number,
  ) {
    super();
  }
  eq(other: WidgetType) {
    if (!(other instanceof Check)) return false;
    return other.done === this.done && other.at === this.at;
  }
  toDOM(view: EditorView) {
    const box = view.dom.ownerDocument.createElement("span");
    box.className = "cm-check";
    box.dataset.done = String(this.done);
    box.setAttribute("role", "checkbox");
    box.setAttribute("aria-checked", String(this.done));
    box.addEventListener("mousedown", (event) => {
      event.preventDefault();
      view.dispatch({
        changes: { from: this.at, to: this.at + 3, insert: this.done ? "[ ]" : "[x]" },
        userEvent: "input.check",
      });
    });
    return box;
  }
  ignoreEvent() {
    return true;
  }
}

class Said extends WidgetType {
  constructor(readonly kind: Callout) {
    super();
  }
  eq(other: WidgetType) {
    if (!(other instanceof Said)) return false;
    return other.kind === this.kind;
  }
  toDOM(view: EditorView) {
    const one = view.dom.ownerDocument.createElement("span");
    one.className = "cm-callout-said";
    const say = view.state.facet(hosted).say;
    one.textContent = say(`said${this.kind}`);
    if (this.kind === "idea") return one;
    one.classList.add("asks");
    one.setAttribute("role", "button");
    one.setAttribute("aria-label", say("calloutMenu"));
    one.title = say("calloutMenu");
    one.addEventListener("mousedown", (event) => {
      event.preventDefault();
      const at = view.posAtDOM(one);
      view.dispatch({ selection: { anchor: view.state.doc.lineAt(at).to } });
      view.dom.dispatchEvent(new CustomEvent(CALLOUT_ASKED));
    });
    return one;
  }
  ignoreEvent() {
    return true;
  }
}

class Glyph extends WidgetType {
  constructor(
    readonly name: string,
    readonly hue?: string,
  ) {
    super();
  }
  eq(other: WidgetType) {
    if (!(other instanceof Glyph)) return false;
    return other.name === this.name && other.hue === this.hue;
  }
  toDOM(view: EditorView) {
    const page = view.dom.ownerDocument;
    const held = page.createElement("span");
    held.className = this.hue ? `cm-glyph ico-${this.hue}` : "cm-glyph";
    const svg = page.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    svg.innerHTML = markup(this.name) ?? "";
    held.append(svg);
    return held;
  }
}

const TAG = new RegExp(`${TAG_EDGE}#(${TAG_WORD})`, "gu");

// A tag reads as a chip once saved, so it wears one while it is written; «#1234» is a ticket, not a tag.
const tagged = (state: EditorState, from: number, to: number, out: Range<Decoration>[]) => {
  for (const found of state.sliceDoc(from, to).matchAll(TAG)) {
    const at = from + (found.index ?? 0);
    if (found[1].length < 2 || !/\p{L}/u.test(found[1]) || coded(state, at) || anchored(state, at))
      continue;
    out.push(Decoration.mark({ class: "cm-tag" }).range(at, at + found[0].length));
  }
};

class Folding extends WidgetType {
  constructor(readonly head: boolean) {
    super();
  }
  eq(other: WidgetType) {
    return other instanceof Folding && other.head === this.head;
  }
  toDOM(view: EditorView) {
    const one = view.dom.ownerDocument.createElement("span");
    one.className = this.head ? "cm-fold-mark" : "cm-fold-close";
    return one;
  }
}

// Any :::word opens a colon container, as the page reads it, so a nested one never steals its section's fence.
const OPENS = /^:::[\p{L}\p{N}]/u;
const DETAILS = /^:::details ?/;
const CALLED = /^:::(note|tip|important|warning|caution|idea)\s*$/i;

type Fence = {
  readonly at: number;
  readonly head?: RegExpExecArray | null;
  readonly called?: Callout;
};

// A fence counts only as a paragraph of its own, the way the page finds it.
const fenced = (state: EditorState, at: number): string | null => {
  const line = state.doc.line(at);
  const text = line.text.trimStart();
  const indent = line.text.length - text.length;
  if (indent > 3 || !text.startsWith(":::")) return null;
  for (
    let one: SyntaxNode | null = syntaxTree(state).resolveInner(line.from + indent, 1);
    one;
    one = one.parent
  ) {
    if (one.name !== "Paragraph") continue;
    const alone =
      state.doc.lineAt(one.from).number === at && state.doc.lineAt(one.to).number === at;
    return alone ? text : null;
  }
  return null;
};

const sections = (state: EditorState): [Fence, Fence][] => {
  const open: Fence[] = [];
  const found: [Fence, Fence][] = [];
  for (let at = 1; at <= state.doc.lines; at++) {
    const text = fenced(state, at);
    if (text === null) continue;
    if (OPENS.test(text))
      open.push({
        at,
        head: DETAILS.exec(text),
        called: CALLED.exec(text)?.[1].toLowerCase() as Callout | undefined,
      });
    else if (text.trim() === ":::" && open.length) {
      const head = open.pop() as Fence;
      if (head.head || head.called) found.push([head, { at }]);
    }
  }
  return found;
};

export const CALLOUT_ASKED = "tisty-callout";

export const calledSections = (state: EditorState) => {
  if (!state.sliceDoc().includes(":::")) return [];
  return sections(state).flatMap(([head, end]) =>
    head.called && head.called !== "idea"
      ? [{ from: state.doc.line(head.at).from, to: state.doc.line(end.at).to }]
      : [],
  );
};

export const fencePairs = (state: EditorState): Pair[] => {
  if (!state.sliceDoc().includes(":::")) return [];
  return sections(state).map(([head, end]) => {
    const top = state.doc.line(head.at);
    const from = top.from + top.text.length - top.text.trimStart().length;
    const shut = state.doc.line(end.at);
    const openTo = head.called ? top.to : from + (head.head?.[0].length ?? 0);
    return { open: { from, to: openTo }, shut: { from: shut.from, to: shut.to } };
  });
};

const called = (
  state: EditorState,
  shown: boolean,
  from: number,
  to: number,
  kind: Callout,
  out: Range<Decoration>[],
) => {
  for (let at = from; at <= to; at++) {
    const line = state.doc.line(at);
    out.push(Decoration.line({ class: `cm-callout cm-callout-${kind}` }).range(line.from));
    const fence = at === from || at === to;
    if (!fence || shown || touched(state, line.from, line.to) || line.from === line.to) continue;
    const mark =
      at === from ? Decoration.replace({ widget: new Said(kind) }) : Decoration.replace({});
    out.push(mark.range(line.from, line.to));
  }
};

const folded = (state: EditorState, shown: boolean, out: Range<Decoration>[]) => {
  if (!state.sliceDoc().includes(":::")) return;
  for (const [head, shut] of sections(state)) {
    if (head.called) {
      called(state, shown, head.at, shut.at, head.called, out);
      continue;
    }
    const top = state.doc.line(head.at);
    const from = top.from + top.text.length - top.text.trimStart().length;
    out.push(Decoration.line({ class: "cm-fold-head" }).range(top.from));
    if (!shown && !touched(state, top.from, top.to))
      out.push(
        Decoration.replace({ widget: new Folding(true) }).range(
          from,
          from + (head.head?.[0].length ?? 0),
        ),
      );
    for (let at = head.at + 1; at < shut.at; at++)
      out.push(Decoration.line({ class: "cm-fold-body" }).range(state.doc.line(at).from));
    const end = state.doc.line(shut.at);
    out.push(Decoration.line({ class: "cm-fold-end" }).range(end.from));
    if (!shown && !touched(state, end.from, end.to))
      out.push(Decoration.replace({ widget: new Folding(false) }).range(end.from, end.to));
  }
};

// A selection opens nothing in a block: only the caret reaches what has no other way to be written.
const touched = (state: EditorState, from: number, to: number) =>
  state.selection.ranges.some(
    (one) => (one.empty || state.facet(revealing)) && one.from <= to && one.to >= from,
  );

// Nested formats open together, so `***k***` never shows half its marks.
const opened = (state: EditorState, node: SyntaxNode) => {
  for (let one: SyntaxNode | null = node; one && INLINE.has(one.name); one = one.parent) {
    if ((one.name === "Link" || state.facet(revealing)) && touched(state, one.from, one.to))
      return true;
  }
  return false;
};

const spaced = (state: EditorState, at: number) => (state.sliceDoc(at, at + 1) === " " ? 1 : 0);

const lined = (
  state: EditorState,
  from: number,
  to: number,
  kind: string,
  out: Range<Decoration>[],
) => {
  for (let at = state.doc.lineAt(from).number; at <= state.doc.lineAt(to).number; at++) {
    out.push(Decoration.line({ class: kind }).range(state.doc.line(at).from));
  }
};

const quoted = (
  state: EditorState,
  from: number,
  to: number,
  shown: boolean,
  out: Range<Decoration>[],
) => {
  const first = state.doc.lineAt(from);
  const callout = CALLOUT.exec(first.text) ?? IDEA.exec(first.text);
  if (!callout) return lined(state, from, to, "cm-quote", out);
  const kind = callout[3].toLowerCase() as Callout;
  lined(state, from, to, `cm-callout cm-callout-${kind}`, out);
  if (shown) return;
  const head = first.from + callout[1].length;
  const data = callout[4] !== undefined && saysAny(ideaParts(callout[4]));
  const end = data ? first.to : head + callout[2].length;
  out.push(Decoration.replace({ widget: new Said(kind) }).range(head, end));
};

export const ownPair = (state: EditorState, found: RegExpMatchArray, at: number): Pair | null => {
  if (found[4] !== undefined || coded(state, at)) return null;
  if (found[2] !== undefined && found[2] !== "yellow" && !isHue(found[2])) return null;
  const end = at + found[0].length;
  const tail = found[3] !== undefined ? 2 : found[0].length - 2 - (found[1]?.length ?? 0);
  return { open: { from: at, to: at + 2 }, shut: { from: end - tail, to: end } };
};

const owned = (
  state: EditorState,
  from: number,
  to: number,
  shown: boolean,
  out: Range<Decoration>[],
) => {
  const text = state.sliceDoc(from, to);
  for (const found of text.matchAll(owning())) {
    const at = from + (found.index ?? 0);
    const end = at + found[0].length;
    if (shown || coded(state, at) || (state.facet(revealing) && touched(state, at, end))) continue;
    if (found[4] !== undefined) {
      const hue = found[5];
      if (!known(found[4]) || (hue !== undefined && !isHue(hue))) continue;
      out.push(Decoration.replace({ widget: new Glyph(found[4], hue) }).range(at, end));
      continue;
    }
    const pair = ownPair(state, found, at);
    if (!pair) continue;
    out.push(Decoration.replace({}).range(pair.open.from, pair.open.to));
    out.push(Decoration.replace({}).range(pair.shut.from, pair.shut.to));
  }
};

const listed = (state: EditorState, mark: SyntaxNode, shown: boolean, out: Range<Decoration>[]) => {
  const item = mark.parent;
  const marker = item?.getChild("Task")?.getChild("TaskMarker");
  if (marker) {
    const done = /x/i.test(state.sliceDoc(marker.from, marker.to));
    if (done)
      out.push(Decoration.line({ class: "cm-done" }).range(state.doc.lineAt(mark.from).from));
    if (!shown) {
      const widget = new Check(done, marker.from);
      out.push(
        Decoration.replace({ widget }).range(mark.from, marker.to + spaced(state, marker.to)),
      );
    }
    return;
  }
  if (!shown && item?.parent?.name === "BulletList") {
    const widget = new Bullet();
    out.push(Decoration.replace({ widget }).range(mark.from, mark.to + spaced(state, mark.to)));
  }
};

// The properties at the top are written as they are, not read as a rule and a title; returns where they end.
const fronted = (state: EditorState, out: Range<Decoration>[]): number => {
  const held = frontLines(state.doc.toString());
  if (!held) return 0;
  for (let one = 1; one <= held.length; one++)
    out.push(Decoration.line({ class: "cm-front" }).range(state.doc.line(one).from));
  return state.doc.line(held.length).to + 1;
};

// What the block shows while it is written: the page's own look, with Markdown's marks kept out of sight.
export const seen = (
  state: EditorState,
  ranges: readonly { from: number; to: number }[],
): DecorationSet => {
  const shown = state.field(marksShown, false) ?? false;
  const out: Range<Decoration>[] = [];
  const hide = (from: number, to: number) => {
    if (!shown && to > from && !state.sliceDoc(from, to).includes("\n"))
      out.push(Decoration.replace({}).range(from, to));
  };
  const past = fronted(state, out);
  for (const range of ranges) {
    const from = Math.max(range.from, past);
    const to = range.to;
    if (from > to) continue;
    syntaxTree(state).iterate({
      from,
      to,
      enter: (node) => {
        const level = HEADING.exec(node.name);
        // A lone # may still become a tag, so it reads as a title only once a space follows it.
        if (level && /^#+$/.test(state.doc.lineAt(node.from).text)) return false;
        if (level)
          out.push(
            Decoration.line({ class: `cm-h${level[1]}` }).range(state.doc.lineAt(node.from).from),
          );
        if (node.name === "Image" || node.name === "FencedCode" || node.name === "CodeBlock")
          return false;
        if (node.name === "HeaderMark" && node.node.parent?.name.startsWith("ATXHeading")) {
          hide(node.from, node.to + spaced(state, node.to));
        }
        if (node.name === "Blockquote") quoted(state, node.from, node.to, shown, out);
        if (node.name === "QuoteMark") hide(node.from, node.to + spaced(state, node.to));
        if (node.name === "ListMark") listed(state, node.node, shown, out);
        if (node.name === "Link" && node.node.getChild("URL"))
          out.push(Decoration.mark({ class: "cm-link" }).range(node.from, node.to));
        if (MARKS.has(node.name)) {
          const parent = node.node.parent;
          if (parent?.name === "Link" && !parent.getChild("URL")) return true;
          // An address written bare is words, also inside bold: only a link's own is a mark.
          if (node.name === "URL" && parent?.name !== "Link") return true;
          if (parent && INLINE.has(parent.name) && !opened(state, parent)) hide(node.from, node.to);
        }
        return true;
      },
    });
    owned(state, from, to, shown, out);
    tagged(state, from, to, out);
  }
  folded(state, shown, out);
  if (!shown) waiting(state, out);
  return Decoration.set(out, true);
};

const seeing = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = seen(view.state, view.visibleRanges);
    }
    update(update: ViewUpdate) {
      const flipped = update.transactions.some((one) => one.effects.some((it) => it.is(showMarks)));
      if (update.docChanged || update.viewportChanged || update.selectionSet || flipped) {
        this.decorations = seen(update.state, update.view.visibleRanges);
      }
    }
  },
  { decorations: (one) => one.decorations },
);

export const visual = [
  marksShown,
  seeing,
  EditorView.atomicRanges.of((view) => {
    const all = view.plugin(seeing)?.decorations;
    if (!all) return Decoration.none;
    const out: Range<Decoration>[] = [];
    all.between(0, view.state.doc.length, (from, to, one) => {
      if (from < to && !one.spec.class) out.push(one.range(from, to));
    });
    return Decoration.set(out);
  }),
];
