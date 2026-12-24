import type { DocRead, DocWritten, TistyMethods } from "tisty-api";
import type { Change } from "./board";
import { call, Refused } from "./bridge";

export const PAUSE_MS = 700;
const TRIES = 3;

type Move = TistyMethods["docs.moveEntry"];
export type To = Pick<Move["args"], "kind" | "to">;

export interface Sheet {
  readonly doc: DocRead;
  readonly body: string;
}

export interface Keeper {
  change(change: Change): void;
  flush(): Promise<void>;
  look(): Promise<void>;
  move(heading: string, text: string, to: To): Promise<Move["value"]>;
}

const hold = (text: string | null) =>
  void call<null>("sheet.hold", { text }).catch(() => undefined);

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
    doc = await call<DocRead>("docs.get", { id });
    const there = doc.body.text;
    const had = waiting.length > 0;
    if (there === body) waiting = [];
    else if (there === tried.text) waiting = waiting.slice(tried.changes);
    tried = { text: "", changes: 0 };
    body = waiting.reduce((said, change) => change(said), there);
    if (had) hold(waiting.length > 0 ? body : null);
    show();
  };
  const write = async () => {
    for (let left = TRIES; waiting.length > 0 && left > 0; left -= 1) {
      if (!doc?.print) throw new Refused("unfit");
      const sent = waiting;
      const text = body;
      if (text === doc.body.text) {
        waiting = [];
        hold(null);
        return;
      }
      tried = { text, changes: sent.length };
      try {
        const { print } = await call<DocWritten>("docs.update", { id, print: doc.print, text });
        doc = { ...doc, print, body: { ...doc.body, text } };
        waiting = waiting.slice(sent.length);
        tried = { text: "", changes: 0 };
      } catch (why) {
        if (!(why instanceof Refused) || why.message !== "changed" || left === 1) throw why;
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
    change(change) {
      waiting = [...waiting, change];
      body = change(body);
      hold(body);
      show();
      clearTimeout(timer);
      timer = setTimeout(() => void flush(), PAUSE_MS);
    },
    flush,
    look,
    async move(heading, text, to) {
      await flush();
      if (waiting.length > 0 || !doc?.print) throw new Refused("changed");
      const made = await call<Move["value"]>("docs.moveEntry", {
        doc: id,
        heading,
        text,
        print: doc.print,
        ...to,
      });
      await look();
      return made;
    },
  };
}
