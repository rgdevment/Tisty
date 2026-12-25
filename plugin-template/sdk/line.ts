import { patienceFor } from "./patience.ts";

// Tisty runs four calls of a plugin at once, of all its pages together: two pages reading leave none refused.
const READS_AT_ONCE = 2;
// Tisty keeps 32 waiting, and refuses the next one with no place in its line.
const WRITES_AT_ONCE = 16;
const AGAIN_MS = 100;
const READS_WAIT_MS = 6_000;
// What asks the person counts from their click, which lasts a second.
const ASKS_WAIT_MS = 700;

const READS = /\.(?:list|get|search|check|plan|fetch)/;

export const isRead = (method: string): boolean => READS.test(method);
export const isWrite = (method: string): boolean =>
  /^(?:block|docs|store|tasks)\./.test(method) && patienceFor(method) === null;

// Each says all there is to say, so a later one takes the place of an earlier one that Tisty was busy for.
export const isReplaced = (method: string): boolean =>
  /^(?:(?:block|sheet)\.hold|(?:block|card|sheet)\.resize|block\.(?:propose|setDrawing|update))$/.test(
    method,
  );
// Two of these may speak of different things, so none is left out, and they go in order.
export const isInOrder = (method: string): boolean => /^(?:tree\.show|ui\.setItems)$/.test(method);

const rest = (ms: number) => new Promise((done) => setTimeout(done, ms));

async function unlessBusy<T>(
  work: () => Promise<T>,
  isBusy: (why: unknown) => boolean,
  within: number,
  isWanted = () => true,
): Promise<T> {
  const until = Date.now() + within;
  for (;;) {
    try {
      return await work();
    } catch (why) {
      if (!isBusy(why) || Date.now() + AGAIN_MS > until) throw why;
      await rest(AGAIN_MS);
      if (!isWanted()) throw why;
    }
  }
}

export type Line = <T>(method: string, work: () => Promise<T>) => Promise<T>;

function turns(atOnce: number) {
  const next: (() => void)[] = [];
  let running = 0;
  return async <T>(work: () => Promise<T>): Promise<T> => {
    if (running < atOnce) running += 1;
    else await new Promise<void>((mine) => next.push(mine));
    try {
      return await work();
    } finally {
      const after = next.shift();
      if (after) after();
      else running -= 1;
    }
  };
}

/** Reads and writes take turns, and the rest goes at once: what a page holds may be all that is left of it when it goes. What finds Tisty busy is asked again; what writes, Tisty holds in its line. */
export function openLine(isBusy: (why: unknown) => boolean): Line {
  const reading = turns(READS_AT_ONCE);
  const writing = turns(WRITES_AT_ONCE);
  const latest = new Map<string, symbol>();
  const showing = turns(1);
  return (method, work) => {
    // What the plugin keeps is read as its last writes left it, so it waits behind them.
    if (/^store\.(?:get|list)$/.test(method)) {
      return writing(() => unlessBusy(work, isBusy, READS_WAIT_MS));
    }
    if (isRead(method)) return reading(() => unlessBusy(work, isBusy, READS_WAIT_MS));
    if (isInOrder(method)) return showing(() => unlessBusy(work, isBusy, ASKS_WAIT_MS));
    if (isReplaced(method)) {
      const mine = Symbol(method);
      latest.set(method, mine);
      return unlessBusy(work, isBusy, ASKS_WAIT_MS, () => latest.get(method) === mine);
    }
    // Asked again from here, it would land over a later one, and be lost with the page.
    return isWrite(method) ? writing(work) : unlessBusy(work, isBusy, ASKS_WAIT_MS);
  };
}

/** Runs one at a time; asked while it runs, however many times, it runs once more at the end. */
export function oneAtATime(run: () => Promise<void>): () => void {
  let running = false;
  let again = false;
  const start = async () => {
    running = true;
    do {
      again = false;
      await run().catch((why) => console.warn("it was not done", why));
    } while (again);
    running = false;
  };
  return () => {
    if (running) again = true;
    else void start();
  };
}
