import { t } from "../locales";
import { type Caret, carriedAcross } from "./pageCaret";
import { lineEnd, lineStart } from "./pageEdits";
import { elementOf } from "./pageNodes";
import { type Kept, keptUnlaid, type Writer } from "./pageWriter";

/** A step of the caret by one letter, one line or to its line's edge, as the browser names it. */
export type Step = {
  readonly key: KeyboardEventInit;
  readonly way: "left" | "right" | "backward" | "forward";
  readonly by: "character" | "line" | "lineboundary";
  readonly reaching: boolean;
};

/** What a key pressed behind a step that waits asks to write; words that came with no key, as dictated ones, have none. */
export type KeyBehind = {
  readonly kind: string | null;
  readonly data: string | null;
  readonly key: KeyboardEventInit | null;
};

type Owed = Step | KeyBehind;

const isStep = (one: Owed): one is Step => "way" in one;

// Nothing waits on a drawing that does not come: past this the keys go on the page as it is shown.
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

type Acts = {
  readonly write: (kind: string, data: string | null) => void;
  readonly stepped: () => void;
  /** The field of a formula or a diagram: on its way when a key asked for it, and what takes the keys once open. */
  readonly field: {
    readonly opens: () => Promise<void> | null;
    readonly isOpen: () => boolean;
    readonly typedIn: (kind: string, data: string | null) => boolean;
    readonly steppedIn: (step: Omit<Step, "key">) => boolean;
    readonly caughtUp: () => void;
  };
};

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
  // The words and the place in them that what waits was pressed on.
  let owedOn: { readonly text: string; readonly kept: Kept | null } | null = null;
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

  const basedHere = () => {
    owedOn = { text: hands.text(), kept: writer.kept };
  };

  // Another writer may change the words meanwhile, as an agent, a paste that lands late or a field put back, and move the
  // caret with them: what waits goes on from its own place, carried into the words there are now.
  const carried = () => {
    const text = hands.text();
    if (!owedOn || owedOn.text === text) return;
    const { kept, text: was } = owedOn;
    if (kept && !acts?.field.isOpen()) {
      const across = carriedAcross(was, text);
      const at = across(kept.at);
      const chosenFrom = kept.chosenFrom === undefined ? undefined : across(kept.chosenFrom);
      // The page may have laid it there already, and laid again a line not written yet would be opened twice.
      if (writer.kept?.at !== at || writer.kept.chosenFrom !== chosenFrom) {
        writer.kept = { ...kept, node: page.body, offset: -1, at, chosenFrom };
        caret.caretLaid();
      }
    }
    basedHere();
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
    if (!owed.length) basedHere();
    owed.push(step);
    patience ??= setTimeout(overdue, OWED_PATIENCE_MS);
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

  /** Whether a key just asked for a field that is not open yet: whatever is pressed meanwhile is for it. */
  const opening = () => !taking && Boolean(acts?.field.opens());

  /** Whether the key waits behind a step, or for the field a key just asked for, and so is not to be taken yet. */
  const held = (one: Owed): boolean => {
    const opens = opening() && !owed.length ? acts?.field.opens() : null;
    if (!waiting() && !opens) return false;
    owed.push(one);
    if (opens) {
      basedHere();
      void opens.then(() => takenInOrder());
    }
    patience ??= setTimeout(overdue, OWED_PATIENCE_MS);
    return true;
  };

  const emptied = () => {
    clearTimeout(patience);
    clearTimeout(soon);
    patience = undefined;
    owed = [];
    owedOn = null;
  };

  /** With no page to take the steps on, they are dropped and what was typed is written where the caret stands. */
  const givenUp = () => {
    if (!waiting()) return;
    const words: KeyBehind[] = [];
    for (const one of owed) {
      if (isStep(one) || one.kind === null) continue;
      // A delete behind a step takes what was typed there; with nothing typed before it, it goes with the step.
      if (!one.kind.startsWith("delete")) words.push(one);
      else if (one.kind.endsWith("Backward")) words.pop();
    }
    if (hands.ours?.() !== false) carried();
    emptied();
    if (words.length && hands.ours?.() === false) return hands.lost?.(t("keyNoPlace"));
    taking = true;
    try {
      for (const { kind, data, key } of words) {
        // Beside a block chosen whole there is no caret, and the page begins a line for the letter it hears.
        const heard = writer.kept === null && kind === "insertText" && key;
        if (kind && (!heard || leftToBrowser(heard))) acts?.write(kind, data);
      }
    } finally {
      taking = false;
    }
  };

  // The page hears the key again, so whoever would have taken it takes it now, and only then is it the browser's.
  const leftToBrowser = (key: KeyboardEventInit) => {
    const event = new KeyboardEvent("keydown", { ...key, bubbles: true, cancelable: true });
    const heard = acts?.field.isOpen() ? page.activeElement : page.querySelector(".page");
    return heard?.dispatchEvent(event) ?? false;
  };

  const stepTaken = ({ key, way, by, reaching }: Step) => {
    const left = leftToBrowser(key);
    if (acts?.field.isOpen()) return void (left && acts.field.steppedIn({ way, by, reaching }));
    if (left) page.getSelection()?.modify?.(reaching ? "extend" : "move", way, by);
    acts?.stepped();
  };

  const keyTaken = ({ kind, data, key }: KeyBehind) => {
    if ((key && !leftToBrowser(key)) || !kind || acts?.field.typedIn(kind, data)) return;
    acts?.write(kind, data);
  };

  /** The keys that waited go in the order they came, a step only once the page is drawn, unless `asShown` says not to wait. */
  const takenInOrder = (asShown = false) => {
    // What waits for a field is not the page's to take, whatever is drawn before it opens.
    if (!waiting() || opening()) return;
    if (hands.ours?.() === false) return givenUp();
    carried();
    if (writer.kept === null && !acts?.field.isOpen()) return givenUp();
    taking = true;
    try {
      for (let one = owed[0]; one; one = owed[0]) {
        // A step reads the page, so one behind a key just written waits for that key's drawing too.
        if (isStep(one) && behind() && !asShown && !acts?.field.isOpen()) break;
        owed = owed.slice(1);
        if (isStep(one)) stepTaken(one);
        else keyTaken(one);
        basedHere();
        const opens = owed.length ? acts?.field.opens() : null;
        if (!opens) continue;
        void opens.then(() => takenInOrder());
        break;
      }
      // The page chooses a drawing a step passed over a moment later, and what comes next would find it unchosen.
      if (asShown) acts?.field.caughtUp();
    } finally {
      taking = false;
      if (!owed.length) emptied();
      else if (patience !== undefined) {
        clearTimeout(patience);
        patience = setTimeout(overdue, OWED_PATIENCE_MS);
      }
    }
  };

  /** The page was drawn: what waited goes once it is painted, as a block written anew is no line to step to before. */
  const drawn = () => {
    if (!waiting()) return;
    clearTimeout(soon);
    const unpainted = setTimeout(() => takenInOrder(), PAINT_PATIENCE_MS);
    soon = unpainted;
    page.defaultView?.requestAnimationFrame(() => {
      if (soon !== unpainted) return;
      clearTimeout(unpainted);
      soon = setTimeout(() => takenInOrder());
    });
  };

  /**
   * What comes next cannot wait, as a click, a shortcut or an accent, so what waits goes first on the page as it is shown.
   * A field on its way takes the focus all the same, so its keys go on waiting for it.
   */
  const letGo = () => takenInOrder(true);

  const overdue = () => (opening() ? givenUp() : takenInOrder(true));

  /** Nothing is waited for any longer, not even a field. */
  const stop = () => {
    letGo();
    givenUp();
  };

  return { actsBy, due, taken, held, opening, waiting, letGo, stop, drawn };
};
