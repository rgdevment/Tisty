import { call } from "../../sdk/bridge.ts";
import { asDraft, type Draft, isSame, woven } from "../core/draft.ts";

const PAUSE_MS = 700;
// Tisty takes a page that does not answer for a hung one, so leaving never waits longer.
const LEAVING_MS = 1_000;
// One for the whole diary, whichever of its pages is on screen.
const KEY = "draft";

interface Screen {
  now(): Draft;
  show(draft: Draft): void;
  isSending(): boolean;
  /** Told why the draft could not be kept, or null once it is. */
  tell(why: unknown): void;
}

export interface Drafts {
  /** Finds what another page of the diary left. */
  look(): Promise<void>;
  /** Keeps what is on the screen after a pause. */
  soon(): void;
  /** Keeps what is on the screen now, or forgets the draft when there is nothing. */
  now(): Promise<void>;
  /** The same for a page about to go, which cannot wait for good. */
  leave(): Promise<void>;
}

const rest = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

/** Keeps on this computer what is written and not sent. */
export function drafts(screen: Screen): Drafts {
  // Nothing is written over what was kept until it was read once.
  let known: Draft | undefined;
  let last: Promise<void> = Promise.resolve();
  let timer: ReturnType<typeof setTimeout> | undefined;

  const read = async () => {
    if (screen.isSending()) return;
    const { value } = await call("store.get", { key: KEY });
    const kept = asDraft(value);
    // An entry sent meanwhile stays in the box until it is known what became of it, and so does what was found.
    if (screen.isSending()) {
      if (known !== undefined && !isSame(kept, known)) known = undefined;
      return;
    }
    const mine = screen.now();
    const next = woven(known ?? null, kept, mine);
    known = kept;
    if (!isSame(next, mine)) screen.show(next);
  };
  const write = async () => {
    let mine = screen.now();
    try {
      if (known === undefined) await read();
      if (known === undefined) return;
      mine = screen.now();
      if (!isSame(mine, known)) {
        await (mine
          ? call("store.set", { key: KEY, value: mine })
          : call("store.delete", { key: KEY }));
      }
      known = mine;
      screen.tell(null);
    } catch (why) {
      screen.tell(mine && why);
    }
  };
  const look = () => read().catch(() => undefined);
  // One at a time: a reading that ended after a later writing would bring back older words.
  const inTurn = (work: () => Promise<void>) => {
    last = last.then(work);
    return last;
  };
  const now = () => {
    clearTimeout(timer);
    return inTurn(write);
  };
  return {
    look: () => inTurn(look),
    soon() {
      clearTimeout(timer);
      timer = setTimeout(() => {
        void inTurn(look);
        void now();
      }, PAUSE_MS);
    },
    now,
    leave: () => Promise.race([now(), rest(LEAVING_MS)]),
  };
}
