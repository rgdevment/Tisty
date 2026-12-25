import type { DocCard } from "tisty-api";
import type { Note } from "../core/board.ts";
import type { Words } from "../words/index.ts";
import { asking } from "./asking.ts";
import { type Docs, filing } from "./filing.ts";

export interface Answers {
  toDoc(note: Note, doc: DocCard, title: string): void;
  toToday(note: Note): void;
  toDay(note: Note, day: string): void;
  /** The documents are needed: somebody is about to choose one. */
  wantsDocs(): void;
  dropAllMarked(notes: readonly Note[]): void;
}

export function questions(answers: Answers, changed: () => void) {
  let filed: ReturnType<typeof filing> | null = null;
  let asked: ReturnType<typeof asking> | null = null;
  let marked: readonly Note[] = [];
  // Closed before it is taken off the page, or the focus would not go back to what opened it.
  const closeFiling = () => {
    filed?.box.close();
    filed = null;
    changed();
  };
  const closeAsking = () => {
    asked?.box.close();
    asked = null;
    changed();
  };

  return {
    boxes: () => [filed?.box ?? null, asked?.box ?? null],
    update(docs: Docs, gone: readonly Note[], words: Words) {
      marked = gone;
      filed?.update(docs, words);
      asked?.update(gone, words);
    },
    file(note: Note, sheet: string, today: string) {
      const mine = filing(note.text, sheet, today, {
        close: closeFiling,
        toToday: () => {
          closeFiling();
          answers.toToday(note);
        },
        toDay: (day) => {
          closeFiling();
          answers.toDay(note, day);
        },
        toDoc: (doc, name) => {
          closeFiling();
          answers.toDoc(note, doc, name);
        },
      });
      filed = mine;
      answers.wantsDocs();
      changed();
      mine.box.showModal();
    },
    dropAll() {
      const mine = asking({
        close: closeAsking,
        drop: () => {
          closeAsking();
          answers.dropAllMarked(marked);
        },
      });
      asked = mine;
      changed();
      mine.box.showModal();
    },
  };
}
