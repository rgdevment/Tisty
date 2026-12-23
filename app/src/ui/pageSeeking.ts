import type { Editing } from "tisty-editor/edit";
import { folded, foldWith } from "../folding";
import { blockMarked, blockRevealed, blockWords } from "../plugins/blocks";
import {
  FOUND as FOUND_COLOUR,
  FOUND_OVER,
  forgetDrawnWords,
  HERE as HERE_COLOUR,
  HERE_INK,
  HERE_OVER,
  type Spot,
} from "../plugins/drawnWords";

export type Sought = { readonly at: number; readonly of: number };

const FOUND = "tisty-found";
const HERE = "tisty-found-here";
const PAINT = "tisty-seeking";
const PAINTED = `::highlight(${FOUND}){background-color:rgb(${FOUND_COLOUR} / ${FOUND_OVER})}::highlight(${HERE}){background-color:rgb(${HERE_COLOUR} / ${HERE_OVER});color:${HERE_INK}}@media screen{[data-sought]{outline:2px solid rgb(${FOUND_COLOUR} / 0.9)}[data-sought="here"]{outline-color:rgb(${HERE_COLOUR} / 0.9)}}`;
const LENT = "figure.plugin-block";

// A mark joins the letter before it, so a hit ending on that letter takes its whole syllable.
const trails = (one: string) => /^\p{M}*$/u.test(folded(one));

const widthAt = (text: string, at: number) => ((text.codePointAt(at) ?? 0) > 0xffff ? 2 : 1);

export const spansIn = (text: string, sought: string): Array<readonly [number, number]> => {
  const wanted = foldWith(sought);
  if (!wanted.trim()) return [];
  const from: number[] = [];
  const plain = foldWith(text, (letters, at) => {
    for (let many = 0; many < letters.length; many++) from.push(at);
  });
  const spans: Array<readonly [number, number]> = [];
  for (
    let hit = plain.indexOf(wanted);
    hit >= 0;
    hit = plain.indexOf(wanted, hit + wanted.length)
  ) {
    let end = from[hit + wanted.length - 1];
    end += widthAt(text, end);
    while (end < text.length && trails(String.fromCodePoint(text.codePointAt(end) ?? 0)))
      end += widthAt(text, end);
    spans.push([from[hit], end]);
  }
  return spans;
};

type Piece = { readonly node: Text; readonly from: number };

const UNREAD = new Set(["STYLE", "SCRIPT", "TEMPLATE"]);

const shown = (element: Element) =>
  !UNREAD.has(element.tagName) &&
  (typeof element.checkVisibility !== "function" || element.checkVisibility());

const blockOf = (sheet: Element, node: Node): Node => {
  let at: Node = node;
  while (at.parentNode && at.parentNode !== sheet) at = at.parentNode;
  return at;
};

const pointIn = (pieces: readonly Piece[], at: number, end: boolean) => {
  let one = pieces[0] as Piece;
  for (const piece of pieces) if (end ? piece.from < at : piece.from <= at) one = piece;
  return { node: one.node, offset: at - one.from };
};

/** A word in what a plugin draws, where the page has no text of its own to take. */
export type Drawn = Omit<Spot, "here"> & { readonly drawn: HTMLElement };

export type Hit = Range | Drawn;

const isRange = (hit: Hit): hit is Range => "startContainer" in hit;

const standing = (hit: Hit) => (isRange(hit) ? hit.startContainer : hit.drawn).isConnected;

const isLent = (node: Node): node is HTMLElement =>
  node.nodeType === Node.ELEMENT_NODE && (node as Element).matches(LENT);

export const hitsIn = (sheet: Element, sought: string): Hit[] => {
  const page = sheet.ownerDocument;
  const walker = page.createTreeWalker(sheet, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  const blocks: Array<{ text: string; pieces: Piece[] } | HTMLElement> = [];
  const seen = new Map<Element, boolean>();
  let block: Node | null = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (isLent(node) && shown(node)) blocks.push(node);
    if (node.nodeType !== Node.TEXT_NODE) continue;
    const holder = node.parentElement;
    if (!holder) continue;
    if (!seen.has(holder)) seen.set(holder, shown(holder));
    if (!seen.get(holder)) continue;
    const owner = blockOf(sheet, node);
    let last = blocks[blocks.length - 1];
    if (owner !== block || !last || !("pieces" in last)) {
      block = owner;
      last = { text: "", pieces: [] };
      blocks.push(last);
    }
    last.pieces.push({ node: node as Text, from: last.text.length });
    last.text += (node as Text).data;
  }
  return blocks.flatMap((one): Hit[] => {
    if (!("pieces" in one))
      return blockWords(one).flatMap((words, label) =>
        spansIn(words, sought).map(([from, to]) => ({ drawn: one, label, from, to })),
      );
    const { text, pieces } = one;
    return spansIn(text, sought).map(([from, to]) => {
      const start = pointIn(pieces, from, false);
      const end = pointIn(pieces, to, true);
      const range = page.createRange();
      range.setStart(start.node, start.offset);
      range.setEnd(end.node, end.offset);
      return range;
    });
  });
};

const marker = () => {
  let were = new Set<HTMLElement>();
  return (all: readonly Hit[], here?: Hit) => {
    const now = new Map<HTMLElement, Drawn[]>();
    for (const one of all)
      if (!isRange(one)) now.set(one.drawn, [...(now.get(one.drawn) ?? []), one]);
    for (const one of were) if (!now.has(one)) blockMarked(one, []);
    for (const [one, spots] of now)
      blockMarked(one, spots, here && !isRange(here) ? here : undefined);
    were = new Set(now.keys());
  };
};

type Painted = { readonly add: (range: Range) => unknown; readonly clear: () => void };

type Painting = Window & {
  readonly CSS?: { readonly highlights?: Map<string, Painted> };
  readonly Highlight?: new (...ranges: Range[]) => Painted;
};

// The page lives in a frame, so the frame's own highlights and rules paint it.
const painter = (page: Document) => {
  if (!page.getElementById(PAINT)) {
    const rules = page.createElement("style");
    rules.id = PAINT;
    rules.textContent = PAINTED;
    page.head?.append(rules);
  }
  const window = page.defaultView as Painting | null;
  const highlights = window?.CSS?.highlights;
  const Highlight = window?.Highlight;
  if (!highlights || !Highlight) return null;
  return {
    paint: (name: string, ranges: Range[]) => {
      const painted = highlights.get(name);
      if (!painted) {
        highlights.set(name, new Highlight(...ranges));
        return;
      }
      painted.clear();
      for (const range of ranges) painted.add(range);
    },
    wipe: () => {
      for (const name of [FOUND, HERE]) {
        highlights.get(name)?.clear();
        highlights.delete(name);
      }
    },
  };
};

export type Seeker = {
  readonly seek: (said: string) => Sought;
  readonly step: (by: number) => Sought;
  readonly again: () => Sought;
  readonly done: (chosen: boolean) => void;
};

const NONE: Sought = { at: 0, of: 0 };

export const pageSeeker = (sheet: Element): Seeker => {
  const page = sheet.ownerDocument;
  const paints = painter(page);
  const marked = marker();
  let said = "";
  let hits: Hit[] = [];
  let at = 0;
  const show = (scroll: boolean): Sought => {
    const hit = hits[at];
    marked(hits, hit);
    if (!hit) {
      paints?.wipe();
      return NONE;
    }
    paints?.paint(FOUND, hits.filter(isRange));
    paints?.paint(HERE, [hit].filter(isRange));
    if (scroll && isRange(hit))
      hit.startContainer.parentElement?.scrollIntoView({ block: "center" });
    if (scroll && !isRange(hit)) blockRevealed(hit.drawn);
    return { at: at + 1, of: hits.length };
  };
  const found = () => {
    hits = said ? hitsIn(sheet, said) : [];
    at = Math.min(at, Math.max(0, hits.length - 1));
  };
  return {
    seek(asked) {
      said = asked;
      at = 0;
      found();
      return show(true);
    },
    step(by) {
      if (hits.some((one) => !standing(one))) found();
      if (hits.length) at = (at + by + hits.length) % hits.length;
      return show(true);
    },
    again() {
      found();
      return show(false);
    },
    done(chosen) {
      const hit = hits[at];
      paints?.wipe();
      marked([]);
      forgetDrawnWords();
      if (!chosen || !hit || !standing(hit)) return;
      const range = isRange(hit) ? hit : page.createRange();
      if (!isRange(hit)) range.selectNode(hit.drawn);
      const window = page.defaultView;
      window?.focus();
      const choice = window?.getSelection();
      choice?.removeAllRanges();
      choice?.addRange(range);
    },
  };
};

export const textSeeker = (view: Editing["view"]): Seeker => {
  let said = "";
  let spans: Array<readonly [number, number]> = [];
  let at = 0;
  const show = (scroll: boolean): Sought => {
    const span = spans[at];
    if (!span) return NONE;
    view.dispatch({ selection: { anchor: span[0], head: span[1] }, scrollIntoView: scroll });
    return { at: at + 1, of: spans.length };
  };
  const found = () => {
    spans = spansIn(view.state.doc.toString(), said);
    at = Math.min(at, Math.max(0, spans.length - 1));
  };
  return {
    seek(asked) {
      said = asked;
      at = 0;
      found();
      return show(true);
    },
    step(by) {
      found();
      if (spans.length) at = (at + by + spans.length) % spans.length;
      return show(true);
    },
    again() {
      found();
      return show(false);
    },
    done(chosen) {
      if (chosen) view.focus();
    },
  };
};
