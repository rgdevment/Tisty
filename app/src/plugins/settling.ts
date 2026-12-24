import type { Method, Methods } from "./bridge";
import { READS } from "./methods";

// A page that asks for one thing after another is still opening between them.
export const SETTLES_AFTER_MS = 120;

const LOOKS: ReadonlySet<string> = new Set([...Object.keys(READS), "store.get", "store.list"]);

export interface Settling {
  readonly methods: Methods;
  /** Its page is there: from now on, a moment with nothing left to read means it has what it shows. */
  loaded(): void;
  stop(): void;
}

export function settling(methods: Methods, onSettled: () => void): Settling {
  let reading = 0;
  let there = false;
  let over = false;
  let calm: ReturnType<typeof setTimeout> | undefined;
  const rested = () => {
    clearTimeout(calm);
    if (over || !there || reading > 0) return;
    calm = setTimeout(() => {
      over = true;
      onSettled();
    }, SETTLES_AFTER_MS);
  };
  const counted = (method: Method): Method => ({
    ...method,
    run: async (args, signal, waiting) => {
      reading += 1;
      clearTimeout(calm);
      try {
        return await method.run(args, signal, waiting);
      } finally {
        reading -= 1;
        rested();
      }
    },
  });
  return {
    methods: Object.fromEntries(
      Object.entries(methods).map(([name, method]) => [
        name,
        LOOKS.has(name) ? counted(method) : method,
      ]),
    ),
    loaded: () => {
      there = true;
      rested();
    },
    stop: () => {
      over = true;
      clearTimeout(calm);
    },
  };
}
