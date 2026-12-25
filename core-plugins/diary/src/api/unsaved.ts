import { call } from "../../sdk/bridge.ts";
import { asDraft, type Draft, isSame, joinedTo, woven } from "../core/draft.ts";

const PAUSE_MS = 700;
// Tisty takes a page that does not answer for a hung one, so leaving never waits longer.
const LEAVING_MS = 1_000;
const READING_MS = 400;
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

// What a page about to go may still wait for a reading, however many it has in turn.
const urging = () => {
  let urge = () => {};
  const urged = new Promise<undefined>((done) => {
    urge = () => void setTimeout(done, READING_MS, undefined);
  });
  return { urge, urged };
};

const at = async (key: string) => asDraft((await call("store.get", { key })).value);
const keep = (key: string, draft: Draft) =>
  draft ? call("store.set", { key, value: draft }) : call("store.delete", { key });

export function drafts(screen: Screen): Drafts {
  // Nothing is written over what was kept until it was read once.
  let known: Draft | undefined;
  let last: Promise<void> = Promise.resolve();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let leaving = urging();
  // Where this page keeps its words while it could not read the draft, which another may have left.
  const own = `${KEY}-${crypto.getRandomValues(new Uint32Array(2)).join("-")}`;
  let apart: Draft = null;
  let joined: string[] = [];
  let joining: Promise<void> | undefined;

  const inTime = <T>(reading: Promise<T>) => Promise.race([reading, leaving.urged]);
  const take = (kept: Draft, base: Draft) => {
    // An entry sent meanwhile stays in the box until it is known what became of it, and so does what was found.
    if (screen.isSending()) {
      if (known !== undefined && !isSame(kept, known)) known = undefined;
      return;
    }
    const mine = screen.now();
    const next = woven(base, kept, mine);
    known = kept;
    if (!isSame(next, mine)) screen.show(next);
  };
  const join = async () => {
    const { items } = await call("store.list", {});
    const others = items.filter((one) => one.startsWith(`${KEY}-`) && one !== own);
    for (const key of others.filter((one) => !joined.includes(one))) {
      const left = await at(key);
      if (screen.isSending()) throw new Error("an entry is on its way");
      const mine = screen.now();
      const next = joinedTo(mine, left);
      if (!isSame(next, mine)) screen.show(next);
      joined.push(key);
    }
  };
  const read = async () => {
    const kept = await inTime(at(KEY));
    if (kept === undefined) return;
    if (known !== undefined || !apart) take(kept, known ?? null);
    else {
      // Read after the draft: another page saves there what it joins before it takes it from here.
      const left = await inTime(at(own));
      if (left === undefined) return;
      const isJoined = !left || isSame(joinedTo(kept, apart), kept);
      take(kept, isJoined ? apart : null);
    }
    if (known === undefined) return;
    // Looked for until it ends well, and once at a time.
    joining ??= join().catch(() => {
      joining = undefined;
    });
    await inTime(joining);
  };
  const write = async () => {
    let mine = screen.now();
    if (known !== undefined && isSame(mine, known) && !apart && joined.length === 0) {
      screen.tell(null);
      return;
    }
    let unread: unknown;
    try {
      // Another page may have kept its words since this one last read.
      await read().catch((why) => {
        unread = why;
      });
      mine = screen.now();
      if (known === undefined) {
        // Not the same words again, which another page may have joined and sent by now.
        if (!isSame(mine, apart)) await keep(own, mine);
        apart = mine;
        if (unread) throw unread;
        return;
      }
      if (apart) joined.push(own);
      apart = null;
      // Only what these words hold: one read late may join the box while they are kept.
      const held = [...joined];
      if (!isSame(mine, known)) await keep(KEY, mine);
      known = mine;
      screen.tell(null);
      for (const key of held) {
        // What stays is tried again, or it would come back once sent.
        const isGone = await keep(key, null).then(
          () => true,
          () => false,
        );
        if (isGone) joined = joined.filter((one) => one !== key);
      }
    } catch (why) {
      screen.tell(mine && why);
    }
  };
  const look = async () => {
    await read().catch(() => undefined);
    if (joined.length > 0) await write();
  };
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
      timer = setTimeout(() => void now(), PAUSE_MS);
    },
    now,
    async leave() {
      const mine = leaving;
      mine.urge();
      await Promise.race([now(), rest(LEAVING_MS)]);
      if (leaving === mine) leaving = urging();
    },
  };
}
