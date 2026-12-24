import { save as intoFile } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef } from "react";
import type { Design } from "tisty-editor/read";
import { docWord, keepFile } from "../core";
import { unlikeSaid } from "../leaving";
import { perCount } from "../locales";
import { saidPlainly } from "../refusal";
import type { Book } from "./usePdfOut";
import { type Dateline, webPage } from "./webPage";
import { drawingsForWord } from "./wordDrawings";

type Leaving = {
  readonly book: () => Promise<Book | null>;
  readonly called: string;
  readonly design?: Design;
  /** The day the document speaks of, said under its title as on paper. */
  readonly dateline?: Dateline;
  readonly onError: (said: string) => void;
};

export const leftAsCode = (many: number): string => perCount("leftNotDrawn", many);

const leaveAsHtml = async (
  { bodies, lent, file }: Book,
  { called, design, dateline, onError }: Leaving,
) => {
  const made = await webPage(bodies, called, undefined, design, dateline, lent, file);
  // Whichever way the export was asked for, what will not leave as seen is said on the dialog that comes before it.
  const where = await intoFile({
    title: unlikeSaid(bodies, "HTML"),
    defaultPath: `${called}.html`,
    filters: [{ name: "HTML", extensions: ["html"] }],
  });
  if (!where) return;
  await keepFile(where, Array.from(new TextEncoder().encode(made.html)));
  if (made.notDrawn) onError(leftAsCode(made.notDrawn));
};

const leaveAsWord = async (
  { bodies, lent, file }: Book,
  { called, dateline, onError }: Leaving,
) => {
  // The diagrams are drawn while the dialog is open, so the file is written as soon as it closes.
  const drawing = drawingsForWord(bodies, { lent, file });
  const where = await intoFile({
    title: unlikeSaid(bodies, "Word"),
    defaultPath: `${called}.docx`,
    filters: [{ name: "Word", extensions: ["docx"] }],
  });
  if (!where) return;
  const { drawings, notDrawn } = await drawing;
  await docWord(bodies, where, dateline, drawings);
  if (notDrawn) onError(leftAsCode(notDrawn));
};

const read = (made: typeof leaveAsHtml) => async (leaving: Leaving) => {
  const book = await leaving.book();
  if (book) await made(book, leaving);
};

// The menu asks from outside the document, so the book is read as it stands when the event lands.
export const useLeaving = (leaving: Leaving) => {
  const now = useRef(leaving);
  now.current = leaving;
  useEffect(() => {
    const run = (made: (one: Leaving) => Promise<void>) => () =>
      made(now.current).catch((e) => now.current.onError(saidPlainly(e)));
    const toHtml = run(read(leaveAsHtml));
    const toWord = run(read(leaveAsWord));
    window.addEventListener("tisty:to-html", toHtml);
    window.addEventListener("tisty:to-word", toWord);
    return () => {
      window.removeEventListener("tisty:to-html", toHtml);
      window.removeEventListener("tisty:to-word", toWord);
    };
  }, []);
};
