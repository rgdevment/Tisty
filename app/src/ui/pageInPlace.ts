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

type Ready = { readonly text: string; readonly now: string; readonly next: string };

type Open = {
  block: Element;
  readonly box: HTMLElement;
  readonly area: HTMLTextAreaElement;
  readonly held: InPlace;
  readonly aside: ((words: string) => void) | null;
  place: InPlaceAt;
  // Where the block stands in the text, while what changed around it still tells.
  span: readonly [number, number] | null;
  was: string;
  ready: Ready | null;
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
  let looking: ReturnType<typeof setTimeout> | undefined;
  let drawing: ReturnType<typeof setTimeout> | undefined;
  let closing: Promise<void> = Promise.resolve();
  // The block a press fell on while another was open, found again by its place if that one's writing draws it anew.
  let pressedOn: { block: Element; held: InPlace; place: InPlaceAt } | null = null;
  let walking: (() => void) | null = null;
  let live = true;
  let opens: Promise<void> | null = null;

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
    const text = hands.text();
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

  const putBack = async (one: Open): Promise<boolean> => {
    const now = one.area.value;
    if (asRead(now) === one.was) {
      if (one.held === "block") blockChanged(one.block, one.was);
      return true;
    }
    for (let tries = 0; tries < 2; tries++) {
      const text = hands.text();
      const ready = one.ready;
      if (ready && ready.text === text && ready.now === now) {
        rewrite(ready.next);
        return true;
      }
      const next = await piecePutBack(text, one.held, one.place, one.was, now).catch(() => null);
      if (next === null) return false;
      if (!live) {
        hands.late?.(text, next);
        return hands.late !== undefined;
      }
      if (hands.text() !== text) continue;
      rewrite(next);
      return true;
    }
    return false;
  };

  const sourceNow = (one: Open, text: string) =>
    one.span
      ? pieceInPlace(text, one.held, { ...one.place, nth: NO_TURN }).catch(() => null)
      : Promise.resolve(null);

  // Words the document has no place for go to what its page keeps aside, so leaving them loses none.
  const setAside = async (one: Open, text: string, says: string | null) => {
    if (!one.aside) return false;
    const now = one.area.value;
    const over =
      says === null
        ? null
        : await piecePutBack(text, one.held, { ...one.place, nth: NO_TURN }, says, now).catch(
            () => null,
          );
    one.aside(over ?? atItsEnd(text, one.held, one.place.language, now));
    if (says !== null && one.block.isConnected) drawnAs(one, says, () => one.block.isConnected);
    hands.lost?.(t("inPlaceAside"));
    return true;
  };

  const unwritten = async (one: Open, text: string) => {
    const says = await sourceNow(one, text);
    const unread = says === one.was;
    // What only reads wrong is given back once to be mended; left again as it was, it goes aside.
    const mends = live && unread && one.refused !== one.area.value;
    if (!mends && (await setAside(one, text, says))) return true;
    one.refused = one.area.value;
    const why = one.aside ? "inPlaceUnread" : "inPlaceUnwritten";
    hands.lost?.(t(unread ? why : "inPlaceMoved"));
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
    clearTimeout(drawing);
    one.box.remove();
    if (chosen) {
      page.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
      choosing.pick(one.block);
    }
    const before = hands.text();
    if (await putBack(one)) return;
    const text = hands.text();
    one.span = one.span && spanAfter(before, text, one.span);
    if (one.span) one.place = { ...one.place, at: one.span[0] };
    if (await unwritten(one, text)) return;
    const block = one.block.isConnected ? one.block : sittingAt(one);
    // With nowhere left to open them again, they go aside at once.
    if (open || !live || !block) return void setAside(one, text, null);
    one.block = block;
    open = one;
    one.area.setAttribute("aria-invalid", "true");
    one.block.after(one.box);
    one.area.focus({ preventScroll: true });
  };

  const close = (chosen: boolean) => {
    closing = closed(chosen);
    return closing;
  };

  const fresh = (one: Open, ready: Ready | null) =>
    Boolean(ready && ready.now === one.area.value && ready.text === hands.text());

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

  /** Words that reached the page from beside it: those of the open block are taken in, or told when both changed. */
  const heard = (was: string, next: string) => {
    const one = open;
    if (!one?.span || was === next) return;
    one.span = spanAfter(was, next, one.span);
    one.ready = null;
    if (!one.span) return;
    one.place = { ...one.place, at: one.span[0] };
    void sourceNow(one, next).then((source) => {
      if (open !== one || source === null || hands.text() !== next) return;
      const mine = asRead(one.area.value);
      if (source === one.was) {
        if (one.theirs !== null) settledAs(one, source);
        return;
      }
      if (mine !== one.was && mine !== source) return clashes(one, source);
      settledAs(one, source);
      if (mine !== source) shownAs(one, source);
    });
  };

  const kept = async (one: Open) => {
    const before = hands.text();
    const now = one.area.value;
    const keep = () => {
      if (open !== one) return;
      settledAs(one, asRead(now));
      one.span = one.span && spanAfter(before, hands.text(), one.span);
    };
    // The window keeps the document as the key arrives, so words already made for it are written first.
    if (one.ready && fresh(one, one.ready)) {
      rewrite(one.ready.next);
      keep();
      return true;
    }
    const done = await putBack(one);
    if (done) keep();
    return done;
  };

  const handedOver = async () => {
    await closing;
    return open ? kept(open) : true;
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
    if (modKey(event) && event.key.toLowerCase() === "s") return void kept(one);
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
    const source = await pieceInPlace(hands.text(), held, place).catch(() => null);
    if (!live) return;
    if (!block.isConnected) block = nthOf(held, was);
    if (source === null || open || !block) return;
    shownOpen(block, held, place, source, source.length);
  };

  const shownOpen = (
    block: Element,
    held: InPlace,
    place: InPlaceAt,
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
      ...{ block, box, area, held, place, was: source, ready: null, refused: null },
      ...{ span: placeOf(block) ?? null, theirs: null, told: null, aside: hands.aside?.() ?? null },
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
    const one = shownOpen(block, held, place, body, caretAt);
    void pieceInPlace(hands.text(), held, place)
      .then((source) => {
        if (open === one && source !== null) one.was = source;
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
    const text = hands.text();
    void putBack(one).then((done) => done || unwritten(one, text));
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
    writing: () => open !== null,
    typedInto,
    typedIn,
    steppedIn,
    caughtUp,
    opens: () => opens,
    isOpen: () => open !== null,
  };
};
