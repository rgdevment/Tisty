export interface Asking<Args extends readonly unknown[], T> {
  /** Asks again only when `since` is not what it was. What was answered before stays until the new one comes. */
  want(name: string, since: string, ...args: Args): void;
  /** What was last answered, or null while nothing has been. */
  of(name: string): T | null;
  /** Forgets all but these. */
  keep(names: readonly string[]): void;
}

interface Asked<T> {
  readonly since: string;
  readonly answer: T | null;
}

/** Keeps what was answered under each name. An answer that comes late never goes over a newer one. */
export function asking<Args extends readonly unknown[], T>(
  ask: (...args: Args) => Promise<T>,
  answered: () => void,
): Asking<Args, T> {
  const all = new Map<string, Asked<T>>();
  return {
    want(name, since, ...args) {
      const before = all.get(name);
      if (before?.since === since) return;
      const mine: Asked<T> = { since, answer: before?.answer ?? null };
      all.set(name, mine);
      void ask(...args).then((answer) => {
        if (all.get(name) !== mine) return;
        all.set(name, { since, answer });
        answered();
      });
    },
    of: (name) => all.get(name)?.answer ?? null,
    keep(names) {
      for (const name of all.keys()) if (!names.includes(name)) all.delete(name);
    },
  };
}
