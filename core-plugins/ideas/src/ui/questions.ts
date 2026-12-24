import type { DocCard } from "tisty-api";
import type { Note } from "../core/board.ts";
import type { Words } from "../words/index.ts";
import { asking } from "./asking.ts";
import { filing } from "./filing.ts";

export interface Answers {
  toDoc(note: Note, doc: DocCard, title: string): void;
  toToday(note: Note): void;
  /** The documents are needed: somebody is about to choose one. */
  wantsDocs(): void;
  dropAllMarked(notes: readonly Note[]): void;
}

const NO_DOCS: readonly DocCard[] = [];

/** The questions over the wall: where an idea goes, and whether many are deleted. */
export function questions(answers: Answers, changed: () => void) {
  let filed: ReturnType<typeof filing> | null = null;
  let asked: ReturnType<typeof asking> | null = null;
  let marked: readonly Note[] = [];
  const closeFiling = () => {
    filed = null;
    changed();
  };
  const closeAsking = () => {
    asked = null;
    changed();
  };

  return {
    boxes: () => [filed?.box ?? null, asked?.box ?? null],
    update(docs: readonly DocCard[] | null, gone: readonly Note[], words: Words) {
      marked = gone;
      filed?.update(docs ?? NO_DOCS, words);
      asked?.update(gone, words);
    },
    file(note: Note, sheet: string) {
      const mine = filing(note.text, sheet, {
        close: closeFiling,
        toToday: () => {
          closeFiling();
          answers.toToday(note);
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
