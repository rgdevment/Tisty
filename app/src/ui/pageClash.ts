import { bytesAt, charsAt } from "tisty-editor/read";
import { t } from "../locales";
import type { InPlace } from "../pieceWindow";
import { changeOf } from "./pageEdits";

type Span = readonly [number, number];

const timesIn = (text: string, piece: string) => text.split(piece).length - 1;

// It still begins where it did, and ends at the first line that closes it as before. With a block more or
// fewer, or with words another block had, what stands there may be that other one.
const closedFrom = (was: string, next: string, from: number, piece: string): Span | null => {
  const closing = `\n${piece.trimEnd().split("\n").pop()}`;
  const at = next.indexOf(closing, from);
  if (at < 0 || timesIn(`\n${next}`, closing) !== timesIn(`\n${was}`, closing)) return null;
  const end = at + closing.length;
  return was.includes(next.slice(from, end)) ? null : [from, end];
};

/** Where a block goes when the text changes, in bytes. Null when its own words cannot tell it from another. */
export const spanAfter = (was: string, next: string, [at, until]: Span): Span | null => {
  const change = changeOf(was, next);
  const [from, end] = [charsAt(was, at), charsAt(was, until)];
  const grown = change.insert.length - (change.to - change.from);
  const inBytes = (start: number, over: number): Span => [
    bytesAt(next, start),
    bytesAt(next, over),
  ];
  if (change.from >= end) return [at, until];
  if (change.to <= from) return inBytes(from + grown, end + grown);
  const piece = was.slice(from, end);
  // One of the same words fewer: the change was in the block itself, not in one written beside it.
  if (timesIn(next, piece) < timesIn(was, piece)) {
    const here = change.from > from ? closedFrom(was, next, from, piece) : null;
    return here && inBytes(...here);
  }
  const found = next.indexOf(piece);
  const alone = found >= 0 && next.indexOf(piece, found + 1) < 0;
  return alone ? inBytes(found, found + piece.length) : null;
};

const TONGUE: Record<InPlace, string> = {
  formula: "math",
  diagram: "mermaid",
  widget: "widget",
  block: "",
};

/** The document with the words of a block that has no place left in it, in a fence of their own at its end. */
export const atItsEnd = (
  text: string,
  held: InPlace,
  language: string | undefined,
  now: string,
) => {
  const longest = Math.max(2, ...Array.from(now.matchAll(/`+/g), ([ticks]) => ticks.length));
  const fence = "`".repeat(longest + 1);
  return `${text.trimEnd()}\n\n${fence}${language ?? TONGUE[held]}\n${now.trimEnd()}\n${fence}\n`;
};

/** Says over the open words that the block changed elsewhere, and hands the choice to the person. */
export const clashTold = (
  page: Document,
  chosen: { readonly mine: () => void; readonly theirs: () => void; readonly leave: () => void },
): HTMLElement => {
  const told = page.createElement("div");
  told.className = "in-place-clash";
  told.setAttribute("role", "alert");
  const said = page.createElement("span");
  said.textContent = t("inPlaceClash");
  const asks = (label: string, act: () => void) => {
    const one = page.createElement("button");
    one.type = "button";
    one.textContent = label;
    // The words keep the focus, whose leaving would close them before the click.
    one.addEventListener("mousedown", (event) => event.preventDefault());
    one.addEventListener("click", (event) => {
      event.stopPropagation();
      act();
    });
    return one;
  };
  told.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      chosen.leave();
    }
    event.stopPropagation();
  });
  told.append(said, asks(t("inPlaceMine"), chosen.mine), asks(t("inPlaceTheirs"), chosen.theirs));
  return told;
};
