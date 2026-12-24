export interface Asked<T> {
  /** What it was last asked for. */
  readonly since: string;
  /** What was last answered, or null while nothing has been. */
  readonly answer: T | null;
  /** Whether that answers what was last asked, and not something before it. */
  readonly isNow: boolean;
}

export interface Asking<Args extends readonly unknown[], T> {
  /** Asks again only when `since` is not what it was, and ends once that is answered. */
  want(name: string, since: string, ...args: Args): Promise<void>;
  of(name: string): Asked<T> | null;
  /** Forgets all but these. */
  keep(names: readonly string[]): void;
}

/** Keeps what was answered under each name. An answer that comes late never goes over a newer one. */
export function asking<Args extends readonly unknown[], T>(
  ask: (...args: Args) => Promise<T>,
  answered: () => void,
): Asking<Args, T> {
  const all = new Map<string, Asked<T>>();
  const going = new Map<string, Promise<void>>();
  const hear = async (name: string, mine: Asked<T>, args: Args) => {
    const answer = await ask(...args);
    if (all.get(name) !== mine) return;
    all.set(name, { since: mine.since, answer, isNow: true });
    answered();
  };
  return {
    async want(name, since, ...args) {
      const before = all.get(name);
      if (before?.since === since) return going.get(name);
      const mine: Asked<T> = { since, answer: before?.answer ?? null, isNow: false };
      all.set(name, mine);
      const heard = hear(name, mine, args);
      going.set(name, heard);
      return heard;
    },
    of: (name) => all.get(name) ?? null,
    keep(names) {
      for (const name of all.keys()) {
        if (names.includes(name)) continue;
        all.delete(name);
        going.delete(name);
      }
    },
  };
}
