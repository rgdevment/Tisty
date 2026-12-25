import { drawnAgain } from "tisty-editor/read";
import { t, type Word } from "../locales";
import {
  formulaDrawn,
  type InPlace,
  type InPlaceAt,
  pieceInPlace,
  piecePutBack,
} from "../pieceWindow";
import { BLOCK_PRESSED, blockChanged, blockOpens, blocksAlike } from "../plugins/blocks";
import { DOUBLE_MS } from "./dressing";
import { lineKey, modKey } from "./macKeys";
import { type Caret, carriedAcross } from "./pageCaret";
import type { Choosing } from "./pageChoosing";
import { atItsEnd, clashTold, spanAfter } from "./pageClash";
import { charAfter, charBefore, lineEnd, lineStart } from "./pageEdits";
import { topsOf } from "./pageMoving";
import { onSheet, WRITABLE } from "./pageNodes";
import { placeOf } from "./pagePlaces";
import { endIn, startIn } from "./pageSpots";
import type { Step } from "./pageStepping";
import { composingKey, type Writer } from "./pageWriter";
import { frameBodyHeld } from "./wordsBack";

const SELECTOR: Record<InPlace, string> = {
  formula: "div.math[data-at]",
  diagram: "figure.diagram[data-at]",
  widget: ".page > figure.widget[data-at]",
  block: "figure.plugin-block.shows[data-at]",
};
const HELD = `${SELECTOR.formula}, ${SELECTOR.diagram}, ${SELECTOR.block}`;
const TYPED = `${HELD}, ${SELECTOR.widget}, figure.plugin-block[data-at]`;
const LABEL: Record<InPlace, Word> = {
  formula: "inPlaceFormula",
  diagram: "inPlaceDiagram",
  widget: "inPlaceWidget",
  block: "inPlaceBlock",
};
const DRAWN_MS = 200;
// Asked by its start alone, a place never falls on the block that stands in its turn.
const NO_TURN = Number.MAX_SAFE_INTEGER;

type Found = { readonly text: string; readonly place: InPlaceAt; readonly says: string | null };

type Ready = { readonly text: string; readonly now: string; readonly next: string };

// Where a block stands in `on`, the text it was last looked for in: `span` is null once its words cannot tell it
// from another.
type Stood = {
  place: InPlaceAt;
  span: readonly [number, number] | null;
  on: string;
  ready: Ready | null;
};

type Open = Stood & {
  block: Element;
  readonly box: HTMLElement;
  readonly area: HTMLTextAreaElement;
  readonly held: InPlace;
  readonly aside: (words: string) => void;
  heard: string;
  was: string;
  writing: Promise<boolean> | null;
  refused: string | null;
  theirs: string | null;
  told: HTMLElement | null;
};

// The core reads a fence a line at a time, each line ending in a break, so the same words compare alike.
const asRead = (said: string) => {
  const lines = said.replace(/\r/g, "").split("\n");
  return said ? lines.map((line) => `${line}\n`).join("") : "";
};

const heldOf = (block: Element): InPlace =>
  block.matches(SELECTOR.formula)
    ? "formula"
    : block.matches(SELECTOR.widget)
      ? "widget"
      : block.matches("figure.plugin-block")
        ? "block"
        : "diagram";

const alikeTo = (page: Document, held: InPlace, language: string | undefined): Element[] =>
  held === "block"
    ? blocksAlike(page, language)
    : Array.from(page.querySelectorAll(SELECTOR[held]));

const languageOf = (block: Element, held: InPlace) =>
  held === "block" ? (block as HTMLElement).dataset.language : undefined;

const placeIn = (page: Document, block: Element, held: InPlace): InPlaceAt | null => {
  const at = placeOf(block)?.[0];
  const language = languageOf(block, held);
  const nth = alikeTo(page, held, language).indexOf(block);
  return at === undefined || nth < 0 ? null : { at, nth, language };
};

const opensWindow = (block: Element) =>
  Boolean(blockOpens(block) ?? block.querySelector('.diagram-bar [data-asked="diagram"]'));

export type InPlaceEditing = ReturnType<typeof inPlaceOn>;

export const inPlaceOn = (
  writer: Writer,
  caret: Caret,
  choosing: Choosing,
  rewrite: (next: string) => void,
) => {
  const { page, hands } = writer;
  let open: Open | null = null;
  // Those still opening or closing, followed as well while the core answers.
  const passing = new Set<Stood>();
  let looking: ReturnType<typeof setTimeout> | undefined;
  let drawing: ReturnType<typeof setTimeout> | undefined;
  let closing: Promise<void> = Promise.resolve();
  let shutting = false;
  // The block a press fell on while another was open, found again by its place if that one's writing draws it anew.
  let pressedOn: { block: Element; held: InPlace; place: InPlaceAt } | null = null;
  let walking: (() => void) | null = null;
  let live = true;
  // Once the page is gone the text may be another document's, so it is read no more.
  let last: string | null = null;
  let opens: Promise<void> | null = null;

  const textNow = () => last ?? hands.text();

  /** The text as it is, with the block found in it again: whoever asks where the block stands asks here. */
  const placed = (one: Stood, text = textNow()) => {
    if (text === one.on) return text;
    one.span = one.span && spanAfter(one.on, text, one.span);
    if (one.span) one.place = { ...one.place, at: one.span[0] };
    one.on = text;
    one.ready = null;
    return text;
  };

  const dark = () => page.documentElement.classList.contains("dark");

  const formulaShown = (one: Open, now: string, still: () => boolean) =>
    formulaDrawn(now)
      .then((mathml) => {
        if (mathml === null || !still()) return;
        const drawn = page.createRange().createContextualFragment(mathml);
        one.block.replaceChildren(drawn, ...one.block.querySelectorAll(":scope > .math-bar"));
      })
      .catch(() => {});

  const drawnAs = (one: Open, now: string, still: () => boolean) => {
    if (one.held === "diagram") void drawnAgain(one.block, now, dark(), still);
    else if (one.held === "formula") void formulaShown(one, now, still);
    else if (one.held === "block") blockChanged(one.block, now);
  };

  const drawnNow = (one: Open) => {
    const now = one.area.value;
    drawnAs(one, now, () => open === one && one.area.value === now && one.block.isConnected);
    const text = placed(one);
    void piecePutBack(text, one.held, one.place, one.was, now)
      .then((next) => {
        if (open === one && next !== null) one.ready = { text, now, next };
      })
      .catch(() => {});
  };

  const written = () => {
    const one = open;
    if (!one) return;
    one.area.rows = Math.max(2, one.area.value.split("\n").length);
    clearTimeout(drawing);
    drawing = setTimeout(() => drawnNow(one), DRAWN_MS);
  };

  const writtenIn = async (one: Open): Promise<boolean> => {
    const now = one.area.value;
    if (asRead(now) === one.was) {
      if (one.held === "block") blockChanged(one.block, one.was);
      return true;
    }
    // Asked again while the text goes on changing under the question.
    for (;;) {
      const text = placed(one);
      const ready = one.ready?.text === text && one.ready.now === now ? one.ready.next : null;
      const next =
        ready ?? (await piecePutBack(text, one.held, one.place, one.was, now).catch(() => null));
      if (next === null) return false;
      if (textNow() !== text) continue;
      if (live) rewrite(next);
      else if (hands.late) hands.late(text, next);
      else return false;
      // What a page already gone has handed over is what the next words of its block go over.
      if (!live) last = next;
      settledAs(one, asRead(now));
      return true;
    }
  };

  // One at a time, so an older answer never lands over newer words.
  const putBack = async (one: Open): Promise<boolean> => {
    while (one.writing) await one.writing;
    one.writing = writtenIn(one);
    const done = await one.writing;
    one.writing = null;
    return done;
  };

  const found = async (one: Open): Promise<Found> => {
    const text = placed(one);
    const place = { ...one.place, nth: NO_TURN };
    const says = one.span ? await pieceInPlace(text, one.held, place).catch(() => null) : null;
    return { text, place, says };
  };

  // Words the document has no place for go to what its page keeps aside, so leaving them loses none.
  const setAside = async (one: Open, at: Found): Promise<void> => {
    const { text, place, says } = at;
    const now = one.area.value;
    const over =
      says === null ? null : await piecePutBack(text, one.held, place, says, now).catch(() => null);
    if (textNow() !== text) return setAside(one, await found(one));
    one.aside(over ?? atItsEnd(text, one.held, place.language, now));
    if (says !== null && one.block.isConnected) drawnAs(one, says, () => one.block.isConnected);
  };

  /** Whether the words the document would not take are given back to be mended; any other goes aside. */
  const givenBack = async (one: Open): Promise<boolean> => {
    const at = await found(one);
    const now = one.area.value;
    // What only reads wrong is given back once; left again as it was, it goes aside.
    const block = one.block.isConnected ? one.block : sittingAt(one);
    if (live && !open && block && at.says === one.was && one.refused !== now) {
      one.block = block;
      one.refused = now;
      hands.lost?.(t("inPlaceUnread"));
      return true;
    }
    await setAside(one, at);
    return false;
  };

  const nthOf = (held: InPlace, { nth, language }: InPlaceAt) =>
    alikeTo(page, held, language)[nth] ?? null;

  const sittingAt = ({ held, place }: Open) =>
    alikeTo(page, held, place.language).find((one) => placeOf(one)?.[0] === place.at) ??
    nthOf(held, place);

  const closed = async (chosen: boolean) => {
    const one = open;
    if (!one) return;
    open = null;
    shutting = true;
    passing.add(one);
    clearTimeout(drawing);
    one.box.remove();
    if (chosen) {
      page.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
      choosing.pick(one.block);
    }
    const goes = (await putBack(one)) || !(await givenBack(one));
    passing.delete(one);
    shutting = false;
    if (goes) return;
    open = one;
    one.area.setAttribute("aria-invalid", "true");
    one.block.after(one.box);
    one.area.focus({ preventScroll: true });
  };

  const close = (chosen: boolean) => {
    closing = closed(chosen);
    return closing;
  };

  const settledAs = (one: Open, source: string) => {
    one.was = source;
    one.theirs = null;
    one.ready = null;
    one.told?.remove();
    one.told = null;
  };

  const shownAs = (one: Open, source: string) => {
    const { area } = one;
    const next = source.replace(/\n$/, "");
    const carried = carriedAcross(area.value, next);
    const [from, to] = [carried(area.selectionStart), carried(area.selectionEnd)];
    clearTimeout(drawing);
    area.value = next;
    area.rows = Math.max(2, next.split("\n").length);
    area.setSelectionRange(from, to);
    drawnAs(one, next, () => open === one && area.value === next && one.block.isConnected);
  };

  const clashes = (one: Open, source: string) => {
    one.theirs = source;
    one.ready = null;
    if (one.told) return;
    one.told = clashTold(page, {
      mine: () => {
        settledAs(one, one.theirs ?? one.was);
        void close(true);
      },
      theirs: () => {
        const theirs = one.theirs ?? one.was;
        settledAs(one, theirs);
        shownAs(one, theirs);
        one.area.focus({ preventScroll: true });
      },
      leave: () => void close(true),
    });
    one.box.prepend(one.told);
  };

  /** The text changed around the open words: what their block says now is taken in, or told when both changed. */
  const heard = (was = textNow()) => {
    // Each change is followed by itself: two told as one could take the block for the one put in its place.
    for (const each of open ? [open, ...passing] : passing) {
      if (each.on !== textNow()) placed(each, was);
      placed(each);
    }
    const one = open;
    if (!one) return;
    const text = placed(one);
    if (one.heard === text) return;
    one.heard = text;
    void found(one).then(({ says }) => {
      if (open !== one || says === null || textNow() !== text) return;
      const mine = asRead(one.area.value);
      if (says === one.was) {
        if (one.theirs !== null) settledAs(one, says);
        return;
      }
      if (mine !== one.was && mine !== says) return clashes(one, says);
      settledAs(one, says);
      if (mine !== says) shownAs(one, says);
    });
  };

  const handedOver = async () => {
    await closing;
    return open ? putBack(open) : true;
  };

  const keyed = (event: KeyboardEvent) => {
    const one = open;
    if (!one || composingKey(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      void close(true);
      return;
    }
    if (modKey(event) && event.key.toLowerCase() === "s") return void putBack(one);
    // A Mac only scrolls with Home and End, in a field as on the page.
    const edge = lineKey(event);
    if (edge) {
      event.preventDefault();
      const way = edge.toStart ? "backward" : "forward";
      steppedIn({ way, by: "lineboundary", reaching: edge.reaching });
    }
    if (event.key === "Tab" && !event.shiftKey && !modKey(event)) {
      event.preventDefault();
      one.area.setRangeText("  ", one.area.selectionStart, one.area.selectionEnd, "end");
      written();
    }
    if (!modKey(event)) event.stopPropagation();
  };

  // The window losing focus keeps the words open; only focus taken elsewhere on the page writes them.
  const left = () => {
    setTimeout(() => {
      const one = open;
      if (!one?.box.isConnected || !page.hasFocus() || one.box.contains(page.activeElement)) return;
      // A block's frame was pressed, with which button not known yet: writing now would draw it anew and lose the press.
      const at = page.activeElement;
      if (at?.localName === "iframe" && at.closest("figure.plugin-block")) return;
      void close(false);
    });
  };

  // The field tells of the keys leaving it once, and they may go on from a block's frame to the rest of the page.
  const wentOn = (event: FocusEvent) => {
    if (open && event.target !== open.area) left();
  };

  // The keys left the open words for the block's own frame, or a menu gave them back elsewhere.
  const leftOpen = (one: Open | null): one is Open =>
    one !== null && !one.box.contains(page.activeElement);

  // A press inside a frame takes the focus before anyone is told of it: one that asks for a menu leaves the words open.
  const pressedInside = (event: Event) => {
    if (leftOpen(open) && event.target === open.block) void close(false);
  };

  const opening = async (asked: Element) => {
    if (open?.block === asked) return open.area.focus({ preventScroll: true });
    const held = heldOf(asked);
    const was = placeIn(page, asked, held);
    if (!was) return;
    await (open ? close(false) : closing);
    // Writing the block left open draws the blocks near it anew, the one asked for among them.
    let block = asked.isConnected ? asked : nthOf(held, was);
    const place = block && placeIn(page, block, held);
    if (!place) return;
    const stood = { place, span: placeOf(block) ?? null, on: textNow(), ready: null };
    passing.add(stood);
    const source = await pieceInPlace(stood.on, held, place).catch(() => null);
    passing.delete(stood);
    if (!live) return;
    if (!block.isConnected) block = nthOf(held, was);
    if (source === null || open || !block) return;
    shownOpen(block, held, stood, source, source.length);
    heard();
  };

  const shownOpen = (
    block: Element,
    held: InPlace,
    stood: Stood,
    source: string,
    caretAt: number,
  ) => {
    const box = page.createElement("div");
    box.className = "in-place";
    box.contentEditable = "false";
    const area = page.createElement("textarea");
    area.spellcheck = false;
    area.setAttribute("aria-label", t(LABEL[held]));
    area.value = source.replace(/\n$/, "");
    area.rows = Math.max(2, area.value.split("\n").length);
    box.append(area);
    area.addEventListener("input", written);
    area.addEventListener("keydown", keyed);
    area.addEventListener("blur", left);
    const one: Open = {
      ...{ ...stood, block, box, area, held, was: source, writing: null, refused: null },
      ...{ theirs: null, told: null, aside: hands.aside(), heard: stood.on },
    };
    open = one;
    // A caret still waiting from a block just written would take the keys back to the page.
    writer.kept = null;
    choosing.letGo(false);
    block.after(box);
    area.focus({ preventScroll: true });
    const at = Math.min(caretAt, area.value.length);
    area.setSelectionRange(at, at);
    return one;
  };

  const typedInto = (block: Element, body: string, caretAt: number) => {
    if (open || !live || !block.matches(TYPED)) return false;
    const held = heldOf(block);
    const place = placeIn(page, block, held);
    if (!place) return false;
    const on = textNow();
    const stood = { place, span: placeOf(block) ?? null, on, ready: null };
    const one = shownOpen(block, held, stood, body, caretAt);
    void pieceInPlace(on, held, place)
      .then((source) => {
        if (open === one && one.heard === on && source !== null) one.was = source;
      })
      .catch(() => {});
    return true;
  };

  // A press on the block being written would take the focus from its words before the click reaches it.
  const pressed = (event: MouseEvent) => {
    const target = event.target as Element | null;
    // Only a press that closes another block's words moves the blocks before its click.
    const block = open ? (target?.closest?.(HELD) ?? null) : null;
    const held = block ? heldOf(block) : null;
    const place = block && held ? placeIn(page, block, held) : null;
    pressedOn = block && held && place ? { block, held, place } : null;
    if (open && target?.closest && open.block.contains(target) && !target.closest(".diagram-bar"))
      event.preventDefault();
    if (!leftOpen(open) || !target?.closest) return;
    if (open.box.contains(target)) return;
    if (!open.block.contains(target)) return void close(false);
    open.area.focus({ preventScroll: true });
  };

  // Writing the block left open moves the blocks under it, or draws them anew, between the press and the click:
  // a click that then lands beside every block goes to the one pressed.
  const pressedAgain = (target: Element, pressing: boolean) => {
    const was = pressedOn;
    pressedOn = null;
    // A click made with keys comes with no press of its own.
    if (!was || !pressing || target.closest(HELD)) return target;
    return was.block.isConnected ? was.block : (nthOf(was.held, was.place) ?? target);
  };

  const clicked = (event: MouseEvent) => {
    const hit = event.target as Element | null;
    if (event.button !== 0 || modKey(event) || !onSheet(page, event) || !hit?.closest) return;
    const target = pressedAgain(hit, event.detail > 0);
    const formula = target.closest(SELECTOR.formula);
    if (formula && (!target.closest(".math-bar") || target.closest('[data-asked="code"]'))) {
      event.stopPropagation();
      event.preventDefault();
      void opening(formula);
      return;
    }
    const figure = target.closest(`${SELECTOR.diagram}, ${SELECTOR.block}`);
    if (!figure || target.closest(".diagram-bar")) return;
    clearTimeout(looking);
    event.stopPropagation();
    if (!opensWindow(figure)) return void opening(figure);
    if (event.detail >= 2) return;
    // A second press opens the window that draws the diagram, so the first waits to see if one comes.
    const held = heldOf(figure);
    const place = placeIn(page, figure, held);
    looking = setTimeout(() => {
      // Meanwhile the block left open may have been written, which draws the others anew.
      const now = figure.isConnected ? figure : place && nthOf(held, place);
      if (now) void opening(now);
    }, DOUBLE_MS);
  };

  const entered = (event: KeyboardEvent) => {
    caughtUp();
    const chosen = choosing.only();
    const plain = !event.shiftKey && !event.altKey && !modKey(event) && !composingKey(event);
    // A quote or an item chosen opens the drawing it holds, when it holds only one.
    const inside = chosen?.matches("blockquote, ul, ol, li") ? chosen.querySelectorAll(HELD) : [];
    const one = chosen?.matches(HELD) ? chosen : inside.length === 1 ? inside[0] : null;
    if (event.key !== "Enter" || !plain || !one) return false;
    event.preventDefault();
    const now = opening(one).finally(() => {
      if (opens === now) opens = null;
    });
    opens = now;
    return true;
  };

  /** Writes in the open field a key that came before it opened, and says whether there was one. */
  const typedIn = (kind: string, data: string | null) => {
    const area = open?.area;
    if (!area) return false;
    let { selectionStart: from, selectionEnd: to } = area;
    const deletes = kind.startsWith("delete");
    if (deletes && from === to) {
      if (kind.endsWith("Backward")) from = charBefore(area.value, from);
      else to = charAfter(area.value, to);
    }
    area.setRangeText(deletes ? "" : (data ?? "\n"), from, to, "end");
    written();
    return true;
  };

  const startOfLine = (words: string, at: number) => (at > 0 ? lineStart(words, at) : 0);

  // The lines of a field, where a key up on the first one goes to its start and one down on the last to its end.
  const lineBeside = (words: string, at: number, back: boolean) => {
    const start = startOfLine(words, at);
    const end = lineEnd(words, at);
    if (back ? start === 0 : end === words.length) return back ? 0 : words.length;
    const other = back ? startOfLine(words, start - 1) : end + 1;
    const over = lineEnd(words, other);
    const under = other + at - start;
    // The same column may fall inside a letter of that line, as an emoji, and the place is then before it.
    return under < over ? charBefore(words, under + 1) : over;
  };

  /** Moves the caret of the open field, as an engine takes no such step in a field it has just been given words in. */
  const steppedIn = ({ way, by, reaching }: Omit<Step, "key">) => {
    const area = open?.area;
    if (!area) return false;
    const { value, selectionStart: from, selectionEnd: to } = area;
    const back = way === "left" || way === "backward";
    const turned = area.selectionDirection === "backward";
    const collapses = !reaching && from !== to;
    const at = collapses ? (back ? from : to) : turned ? from : to;
    const beside = back ? charBefore : charAfter;
    const edge = back ? startOfLine : lineEnd;
    const next =
      by === "line"
        ? lineBeside(value, at, back)
        : by === "lineboundary"
          ? edge(value, at)
          : collapses
            ? at
            : beside(value, at);
    const anchor = reaching ? (turned ? to : from) : next;
    area.setSelectionRange(
      Math.min(anchor, next),
      Math.max(anchor, next),
      next < anchor ? "backward" : "forward",
    );
    return true;
  };

  const tops = () => {
    const sheet = page.querySelector(".page");
    return sheet ? topsOf(sheet) : [];
  };
  const topOfCaret = () => caret.blockOfCaret()?.closest(".page > [data-at]") ?? null;

  const stepped = (from: Element, way: -1 | 1) => {
    const all = tops();
    for (let at = all.indexOf(from) + way; all[at]; at += way) {
      const next = all[at];
      if (next.matches(HELD)) return choosing.pick(next);
      if (!next.matches(WRITABLE)) continue;
      choosing.letGo(false);
      return caret.laidAt(way < 0 ? endIn(next) : startIn(next));
    }
  };

  // The caret cannot stand in a drawing, so an arrow that would pass over one chooses it instead.
  const walked = (event: KeyboardEvent) => {
    const way = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    const plain = !event.shiftKey && !event.altKey && !modKey(event) && !composingKey(event);
    if (!way || !plain || open) return false;
    const chosen = choosing.only();
    if (chosen?.matches(HELD)) {
      event.preventDefault();
      stepped(chosen, way);
      return true;
    }
    const from = choosing.choosing() ? null : topOfCaret();
    const all = tops();
    const at = from ? all.indexOf(from) : -1;
    const beside = all[at + way];
    if (at < 0 || !beside?.matches(HELD)) return false;
    const was = caret.caretSpan()?.from;
    const check = () => {
      if (walking !== check) return;
      walking = null;
      const now = topOfCaret();
      const there = now ? tops().indexOf(now) : -1;
      const stayed = there === at && caret.caretSpan()?.from === was;
      const passed = there < 0 || (way < 0 ? there < at : there > at);
      if ((stayed || passed) && beside.isConnected && !open) choosing.pick(beside);
    };
    walking = check;
    setTimeout(check);
    return false;
  };

  // A key can come before the arrow's moment has passed, so it finds the drawing already chosen.
  const caughtUp = () => walking?.();

  const relaid = () => {
    heard();
    const one = open;
    if (!one) return;
    const inside = one.box.contains(page.activeElement);
    const lost = !inside && one.box.isConnected && page.hasFocus();
    if (lost) one.area.focus({ preventScroll: true });
    if (one.box.isConnected && one.block.isConnected) return;
    const block = one.block.isConnected ? one.block : sittingAt(one);
    if (!block) return;
    one.block = block;
    one.place = { ...one.place, nth: placeIn(page, block, one.held)?.nth ?? one.place.nth };
    if (block.nextElementSibling === one.box) return;
    block.after(one.box);
    one.area.focus({ preventScroll: true });
  };

  // A menu that took the keys gives them back to the page, whose engine leaves them on its body and not in the field.
  const cameBack = () => {
    if (open?.box.isConnected && frameBodyHeld(page.defaultView))
      open.area.focus({ preventScroll: true });
  };

  page.addEventListener(BLOCK_PRESSED, pressedInside);
  page.addEventListener("focusin", wentOn);
  page.defaultView?.addEventListener("focus", cameBack);

  const stop = () => {
    last = hands.text();
    live = false;
    page.removeEventListener(BLOCK_PRESSED, pressedInside);
    page.removeEventListener("focusin", wentOn);
    page.defaultView?.removeEventListener("focus", cameBack);
    walking = null;
    clearTimeout(looking);
    clearTimeout(drawing);
    const one = open;
    open = null;
    if (!one) return;
    one.box.remove();
    void putBack(one).then((done) => done || givenBack(one));
  };

  return {
    pressed,
    clicked,
    entered,
    walked,
    relaid,
    heard,
    stop,
    handedOver,
    writing: () => open !== null || shutting,
    typedInto,
    typedIn,
    steppedIn,
    caughtUp,
    opens: () => opens,
    isOpen: () => open !== null,
  };
};
