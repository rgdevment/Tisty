import { type RefObject, useEffect, useRef } from "react";
import { escapesFrom } from "./noticeFoot";
import type { PageWriting } from "./pageWriting";
import { keysAdrift, WORDS_BACK } from "./wordsBack";

const CARET_RESTS = 400;

export type CaretWish = { file: string; at: number } | null;

export const caretWished = (file: string | undefined, at: number | undefined): CaretWish =>
  file && at !== undefined ? { file, at } : null;

type Reach = {
  room: () => Element | null;
  page: () => Window | null;
  writing: () => { focus: () => void } | null | undefined;
  writer: () => PageWriting | null | undefined;
};

export function useWordsBackHere(inline: boolean | undefined, reach: Reach) {
  const held = useRef(reach);
  held.current = reach;
  useEffect(() => {
    if (inline) return;
    const back = () => {
      const { room, page, writing, writer } = held.current;
      const shown = page();
      if (!keysAdrift(room(), shown)) return;
      const open = writing();
      if (open) return open.focus();
      const hands = writer();
      const stood = hands?.caretAt() ?? null;
      if (!shown || !hands || stood === null) return;
      shown.focus();
      hands.placeAt(stood);
    };
    window.addEventListener(WORDS_BACK, back);
    return () => window.removeEventListener(WORDS_BACK, back);
  }, [inline]);
}

export const caretLaid = (
  wish: RefObject<CaretWish>,
  file: string | undefined,
  page: Document,
  hands: PageWriting,
  text: string,
): boolean => {
  const wished = wish.current;
  if (!wished || wished.file !== file) return false;
  wish.current = null;
  // A page with no words yet waits at its title, where its first keys are laid.
  if (!text.trim()) return false;
  page.defaultView?.focus();
  hands.placeAt(Math.min(wished.at, text.length));
  return true;
};

const heard = new WeakSet<Document>();

// Where the caret rests is told once it stops moving, so the document opens there again.
export const pageHeard = (
  page: Document,
  writer: () => { page: Document; hands: PageWriting } | null,
  file: RefObject<string | undefined>,
  said: RefObject<{ onCaret?: (file: string, at: number) => void }>,
) => {
  escapesFrom(page);
  if (heard.has(page)) return;
  heard.add(page);
  let soon: ReturnType<typeof setTimeout> | undefined;
  page.addEventListener("selectionchange", () => {
    clearTimeout(soon);
    soon = setTimeout(() => {
      const now = writer();
      const at = now?.page === page ? now.hands.caretAt() : null;
      if (file.current && at !== null) said.current.onCaret?.(file.current, at);
    }, CARET_RESTS);
  });
};
