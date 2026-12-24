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

export interface Keeper {
  readonly id: string;
  change(change: Change): void;
  flush(): Promise<void>;
  look(): Promise<void>;
  move(note: Note, to: To): Promise<Moved>;
}

// Each change is kept until it is written, and made again on the newest words when someone else wrote first.
export function keeper(
  id: string,
  shown: (sheet: Sheet) => void,
  failed: (why: unknown) => void,
): Keeper {
  let doc: DocRead | undefined;
  let body = "";
  let waiting: Change[] = [];
  let tried = { text: "", changes: 0 };
  let timer: ReturnType<typeof setTimeout> | undefined;
  let working: Promise<void> = Promise.resolve();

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
    show();
  };
  const write = async () => {
    for (let left = TRIES; waiting.length > 0 && left > 0; left -= 1) {
      if (!doc?.print) throw new Refused("unfit");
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
        if (!(why instanceof Refused) || why.why !== "changed" || left === 1) throw why;
        await read();
      }
    }
  };
  const inTurn = (work: () => Promise<void>): Promise<void> => {
    working = working.then(work).catch(failed);
    return working;
  };
  const flush = () => {
    clearTimeout(timer);
    return inTurn(write);
  };
  const look = () => inTurn(read);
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
      await flush();
      if (waiting.length > 0 || !doc?.print) throw new Refused("changed");
      const made = await moveIdea(id, doc.print, note, to);
      await look();
      return made;
    },
  };
}

/** The keeper of the sheet on screen. The one before writes what it had, and is heard no more. */
export function keeping(
  shown: (sheet: Sheet, isFirst: boolean) => void,
  failed: (why: unknown, wasRead: boolean) => void,
) {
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
        (why) => {
          if (now === mine) failed(why, wasRead);
        },
      );
      now = mine;
      return mine;
    },
  };
}
