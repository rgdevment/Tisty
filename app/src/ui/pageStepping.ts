import type { Caret } from "./pageCaret";
import { lineEnd, lineStart } from "./pageEdits";
import { elementOf } from "./pageNodes";
import { keptUnlaid, type Writer } from "./pageWriter";

/** A step of the caret by one letter, as the browser names it. */
export type Step = {
  readonly key: KeyboardEventInit;
  readonly way: "left" | "right" | "backward" | "forward";
};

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

/**
 * Until the page is drawn again it shows the words before the last key, so a side arrow the browser took there would lose
 * the caret once the drawing lands. A step over a plain letter or a blank is taken in the words; any other waits for the
 * drawing and is taken then, as the key it was.
 */
export const steppingOn = (writer: Writer, caret: Caret) => {
  const { page, hands } = writer;
  let owed: Step[] = [];
  let owedOn: string | null = null;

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
    const kept = writer.kept;
    if (!keptUnlaid(kept) || kept.chosenFrom !== undefined || !behind()) return false;
    const text = hands.text();
    const waits = owedOn === text;
    const back = step.way === "left" || step.way === "backward";
    const next = waits || rightToLeft() ? null : inWords(text, kept.at, back);
    if (next !== null) writer.kept = { ...kept, at: next };
    else {
      owed = waits ? [...owed, step] : [step];
      owedOn = text;
    }
    return true;
  };

  /** The page was drawn: the steps that waited go now, unless the caret or the words moved on meanwhile. */
  const drawn = () => {
    if (owedOn === null) return;
    const same = writer.kept !== null && !writer.kept.placed && hands.text() === owedOn;
    if (same && behind()) return;
    const steps = same ? owed : [];
    owed = [];
    owedOn = null;
    const sheet = page.querySelector(".page");
    for (const { key, way } of steps) {
      const event = new KeyboardEvent("keydown", { ...key, bubbles: true, cancelable: true });
      if (sheet?.dispatchEvent(event)) page.getSelection()?.modify?.("move", way, "character");
    }
  };

  return { taken, drawn };
};
