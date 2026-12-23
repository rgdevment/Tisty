import { call, callForYes, Refused } from "./bridge";

// Tisty runs four calls of a plugin at once, of all its pages together, and refuses the rest.
const AT_ONCE = 2;
const AGAIN_MS = 100;
const READS_WAIT_MS = 6_000;
// What asks the person counts from their click, which lasts a second.
const ASKS_WAIT_MS = 700;

let running = 0;
const line: (() => void)[] = [];

const isBusy = (why: unknown): boolean => why instanceof Refused && why.message === "busy";

const unlessBusy = async <T>(work: () => Promise<T>, within: number): Promise<T> => {
  const until = Date.now() + within;
  for (;;) {
    try {
      return await work();
    } catch (why) {
      if (!isBusy(why) || Date.now() + AGAIN_MS > until) throw why;
      await new Promise((done) => setTimeout(done, AGAIN_MS));
    }
  }
};

const inLine = async <T>(work: () => Promise<T>): Promise<T> => {
  if (running < AT_ONCE) running += 1;
  else await new Promise<void>((mine) => line.push(mine));
  try {
    return await work();
  } finally {
    const next = line.shift();
    if (next) next();
    else running -= 1;
  }
};

export const callInLine = <T>(method: string, args: unknown): Promise<T> =>
  inLine(() => unlessBusy(() => call<T>(method, args), READS_WAIT_MS));

export const askInTime = <T>(method: string, args: unknown): Promise<T> =>
  unlessBusy(() => callForYes<T>(method, args), ASKS_WAIT_MS);
