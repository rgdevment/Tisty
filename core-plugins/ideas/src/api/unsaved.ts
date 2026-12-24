import type { DocRead } from "tisty-api";
import { Refused } from "../../sdk/bridge.ts";
import type { Change, Note } from "../core/board.ts";
import { holdWords, type Moved, moveIdea, readSheet, type To, writeSheet } from "./ideas.ts";

export const PAUSE_MS = 700;
const TRIES = 3;

export interface Sheet {
  readonly doc: DocRead;
  readonly body: string;
}

/** What a keeper does with its sheet by itself. */
export type Doing = "read" | "write";

/** Told each time one ends: with why it failed, or with null. */
export type Ended = (doing: Doing, why: unknown) => void;

export interface Keeper {
  readonly id: string;
  change(change: Change): void;
  /** Writes what waits, and says whether nothing waits any more. */
  flush(): Promise<boolean>;
  look(): Promise<boolean>;
  /** Null when what waited could not be written, so the idea did not go. */
  move(note: Note, to: To): Promise<Moved | null>;
}

// Each change is kept until it is written, and made again on the newest words when someone else wrote first.
export function keeper(id: string, shown: (sheet: Sheet) => void, ended: Ended): Keeper {
  let doc: DocRead | undefined;
  let body = "";
  let waiting: Change[] = [];
  let tried = { text: "", changes: 0 };
  let timer: ReturnType<typeof setTimeout> | undefined;
  let working: Promise<unknown> = Promise.resolve();

  const show = () => {
    if (doc) shown({ doc, body });
  };
  const read = async () => {
    doc = await readSheet(id);
    const there = doc.body.text;
    const had = waiting.length > 0;
    if (there === body) waiting = [];
    else if (there === tried.text) waiting = waiting.slice(tried.changes);
    tried = { text: "", changes: 0 };
    body = waiting.reduce((said, change) => change(said), there);
    if (had) holdWords(waiting.length > 0 ? body : null);
    if (had && waiting.length === 0) ended("write", null);
    show();
  };
  const write = async () => {
    let left = TRIES;
    while (waiting.length > 0) {
      if (!doc?.print) throw new Refused("too-big");
      const sent = waiting;
      const text = body;
      if (text === doc.body.text) {
        waiting = [];
        holdWords(null);
        return;
      }
      tried = { text, changes: sent.length };
      try {
        const { print } = await writeSheet(id, doc.print, text);
        doc = { ...doc, print, body: { ...doc.body, text } };
        waiting = waiting.slice(sent.length);
        tried = { text: "", changes: 0 };
      } catch (why) {
        left -= 1;
        if (!(why instanceof Refused) || why.why !== "changed" || left === 0) throw why;
        await read();
      }
    }
  };
  const inTurn = (doing: Doing, work: () => Promise<void>): Promise<boolean> => {
    const done = working.then(work).then(
      () => {
        ended(doing, null);
        return true;
      },
      (why: unknown) => {
        ended(doing, why);
        return false;
      },
    );
    working = done;
    return done;
  };
  const flush = () => {
    clearTimeout(timer);
    return inTurn("write", write);
  };
  const look = () => inTurn("read", read);
  return {
    id,
    change(change) {
      waiting = [...waiting, change];
      body = change(body);
      holdWords(body);
      show();
      clearTimeout(timer);
      timer = setTimeout(() => void flush(), PAUSE_MS);
    },
    flush,
    look,
    async move(note, to) {
      if (!(await flush())) return null;
      if (!doc?.print) throw new Refused("too-big");
      const made = await moveIdea(id, doc.print, note, to);
      await look();
      return made;
    },
  };
}

/** The keeper of the sheet on screen. The one before writes what it had, and is heard no more. */
export function keeping(shown: (sheet: Sheet, isFirst: boolean) => void, ended: Ended) {
  let now: Keeper | undefined;
  return {
    now: () => now,
    of(id: string): Keeper {
      if (now?.id === id) return now;
      void now?.flush();
      let wasRead = false;
      const mine = keeper(
        id,
        (sheet) => {
          if (now !== mine) return;
          shown(sheet, !wasRead);
          wasRead = true;
        },
        (doing, why) => {
          if (now === mine) ended(doing, why);
        },
      );
      now = mine;
      return mine;
    },
  };
}
