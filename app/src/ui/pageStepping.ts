import { t } from "../locales";
import type { Caret } from "./pageCaret";
import { lineEnd, lineStart } from "./pageEdits";
import { elementOf } from "./pageNodes";
import { keptUnlaid, type Writer } from "./pageWriter";

/** A step of the caret by one letter, one line or to its line's edge, as the browser names it. */
export type Step = {
  readonly key: KeyboardEventInit;
  readonly way: "left" | "right" | "backward" | "forward";
  readonly by: "character" | "line" | "lineboundary";
  readonly reaching: boolean;
};

/** A key pressed behind a step that waits, as the input it asks for. */
export type KeyBehind = { readonly kind: string; readonly data: string | null };

type Owed = Step | KeyBehind;

const isStep = (one: Owed): one is Step => "way" in one;

// Words never wait on a drawing that does not come: past this they are written where the caret is kept.
const OWED_PATIENCE_MS = 4000;
// A window out of sight paints nothing, so what waits for it goes on without.
const PAINT_PATIENCE_MS = 50;

const BLANK = /^[ \t]$/;
const LETTER = /^[\p{L}\p{N},;.?!¿¡'"’…]\p{M}*$/u;
// A letter of a plain or an emphasised word is drawn as it is written; any other may be in a tag, a link or a formula,
// which the page draws its own way.
const WORD = /^(?=.*\p{L})[\p{L}\p{M}\p{N},;.?!¿¡'"’…*_~+=]+$/u;
// A letter read from right to left is crossed the other way round.
const RIGHT_TO_LEFT = /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFF]/;
const LAST_LETTER = /\P{M}\p{M}*$/u;
const FIRST_LETTER = /^\P{M}\p{M}*/u;
// What opens a line is drawn as a bullet, a title or a quote, where no letter is written.
const OPENING = /^[ \t]*(?:(?:>|#{1,6}|[-*+]|\d{1,9}[.)])[ \t]*)+(?:\[[ xX]?\][ \t]*)?/;

type Acts = { readonly key: (one: KeyBehind) => void; readonly stepped: () => void };

export type Stepping = ReturnType<typeof steppingOn>;

/**
 * Until the page is drawn again it shows the words before the last key, so a side arrow the browser took there would lose
 * the caret once the drawing lands. A step over a plain letter or a blank is taken in the words; any other, as one to
 * another line or one that chooses, waits for the drawing and is taken then, as the key it was. The keys pressed behind
 * a step that waits are taken after it, in order, so what is typed lands where the step leads.
 */
export const steppingOn = (writer: Writer, caret: Caret) => {
  const { page, hands } = writer;
  let owed: Owed[] = [];
  let owedOn: string | null = null;
  let taking = false;
  let patience: ReturnType<typeof setTimeout> | undefined;
  let soon: ReturnType<typeof setTimeout> | undefined;
  let acts: Acts | null = null;
  const actsBy = (by: Acts) => {
    acts = by;
  };

  // With no drawing on its way nothing would take a step that waits, so the arrow is the browser's.
  const behind = () => writer.laidFrom !== null || writer.whole;

  const inWords = (text: string, at: number, back: boolean): number | null => {
    const start = lineStart(text, at);
    const end = lineEnd(text, at);
    const before = text.slice(start, at);
    const after = text.slice(at, end);
    const letter = (back ? LAST_LETTER.exec(before) : FIRST_LETTER.exec(after))?.[0];
    if (!letter) return null;
    const next = back ? at - letter.length : at + letter.length;
    if (next < start + (OPENING.exec(text.slice(start, end))?.[0].length ?? 0)) return null;
    if (BLANK.test(letter)) return next;
    if (!LETTER.test(letter)) return null;
    const word = `${/\S*$/.exec(before)?.[0] ?? ""}${/^\S*/.exec(after)?.[0] ?? ""}`;
    return WORD.test(word) && !RIGHT_TO_LEFT.test(word) ? next : null;
  };

  const rightToLeft = () => {
    const holder = elementOf(caret.chosen()?.startContainer) ?? page.body;
    return page.defaultView?.getComputedStyle(holder).direction === "rtl";
  };

  /** Whether the step was taken here, or waits for the drawing, and so is not the browser's to take. */
  const taken = (step: Step): boolean => {
    if (!due()) return false;
    const kept = writer.kept;
    if (!waiting()) {
      const plain = step.by === "character" && !step.reaching;
      if (plain && keptUnlaid(kept) && kept.chosenFrom === undefined) {
        const back = step.way === "left" || step.way === "backward";
        const next = rightToLeft() ? null : inWords(hands.text(), kept.at, back);
        if (next !== null) {
          writer.kept = { ...kept, at: next };
          return true;
        }
      }
    }
    owed.push(step);
    owedOn = hands.text();
    return true;
  };

  /** Whether a step may wait at all: with the page up to date the key is the browser's. */
  const due = () =>
    waiting() ||
    (!taking &&
      writer.kept !== null &&
      writer.kept.offset < 0 &&
      behind() &&
      // A fence just typed opens in place once drawn, and its own field takes the arrows.
      !caret.inTypedFence(writer.kept.at));

  const waiting = () => !taking && owed.length > 0;

  /** Whether the key waits behind a step, and so is not to be written yet. */
  const held = (kind: string, data: string | null): boolean => {
    if (!waiting()) return false;
    owed.push({ kind, data });
    patience ??= setTimeout(letGo, OWED_PATIENCE_MS);
    return true;
  };

  const emptied = () => {
    clearTimeout(patience);
    clearTimeout(soon);
    patience = undefined;
    owed = [];
    owedOn = null;
  };

  /** The caret goes elsewhere, or no drawing came: the steps are dropped and what was typed is written where it stands. */
  const letGo = () => {
    if (!waiting()) return;
    const words: KeyBehind[] = [];
    for (const one of owed) {
      if (isStep(one)) continue;
      // A delete behind a step takes what was typed there; with nothing typed before it, it goes with the step.
      if (!one.kind.startsWith("delete")) words.push(one);
      else if (one.kind.endsWith("Backward")) words.pop();
    }
    const same = hands.ours?.() !== false && hands.text() === owedOn;
    emptied();
    if (words.length && !same) return hands.lost?.(t("keyNoPlace"));
    for (const one of words) acts?.key(one);
  };

  const stepTaken = ({ key, way, by, reaching }: Step) => {
    const sheet = page.querySelector(".page");
    const event = new KeyboardEvent("keydown", { ...key, bubbles: true, cancelable: true });
    if (sheet?.dispatchEvent(event))
      page.getSelection()?.modify?.(reaching ? "extend" : "move", way, by);
    acts?.stepped();
  };

  const takenInOrder = () => {
    if (!waiting()) return;
    if (writer.kept === null || hands.text() !== owedOn) return letGo();
    taking = true;
    try {
      for (let one = owed[0]; one; one = owed[0]) {
        // A step reads the page, so one behind a key just written waits for that key's drawing too.
        if (isStep(one) && behind()) break;
        owed = owed.slice(1);
        if (isStep(one)) stepTaken(one);
        else acts?.key(one);
        owedOn = hands.text();
      }
    } finally {
      taking = false;
      if (!owed.length) emptied();
      else if (patience !== undefined) {
        clearTimeout(patience);
        patience = setTimeout(letGo, OWED_PATIENCE_MS);
      }
    }
  };

  /** The page was drawn: what waited goes once it is painted, as a block written anew is no line to step to before. */
  const drawn = () => {
    if (!waiting()) return;
    clearTimeout(soon);
    const unpainted = setTimeout(takenInOrder, PAINT_PATIENCE_MS);
    soon = unpainted;
    page.defaultView?.requestAnimationFrame(() => {
      if (soon !== unpainted) return;
      clearTimeout(unpainted);
      soon = setTimeout(takenInOrder);
    });
  };

  return { actsBy, due, taken, held, waiting, letGo, drawn };
};
