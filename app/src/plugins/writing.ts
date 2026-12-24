import { MOST_PENDING } from "./bridge";

/** What a plugin may leave in line, of all its pages: many blocks of one document may write at once. */
export const MOST_WRITING = 8 * MOST_PENDING;

interface Write {
  readonly plugin: string;
  readonly doc: string | undefined;
  readonly work: Promise<unknown>;
}

const under = new Set<Write>();
const holding = new Map<() => boolean, { readonly plugin: string; readonly doc: string }>();
let lost: Map<string, string> | null = null;

const docOf = (args: unknown): string | undefined => {
  const { doc, id } = (args ?? {}) as { doc?: unknown; id?: unknown };
  const named = doc ?? id;
  return typeof named === "string" ? named : undefined;
};

const keyOf = (plugin: string, what: string) => `${plugin} ${what}`;

export const landedIn = (plugin: string, doc: string): void => {
  lost?.delete(keyOf(plugin, doc));
};

/** Follows a write from the moment it gets in line, whatever becomes of the page that asked for it. */
export function writing(plugin: string, method: string, args: unknown, work: Promise<unknown>) {
  const doc = docOf(args);
  const one: Write = { plugin, doc, work };
  const key = keyOf(plugin, doc ?? method);
  under.add(one);
  work.then(
    () => {
      under.delete(one);
      lost?.delete(key);
    },
    () => {
      under.delete(one);
      lost?.set(key, plugin);
    },
  );
}

/** Counted for the whole plugin: a page let go leaves its writes in line, and the next page has a bridge of its own. */
export const fullOf = (plugin: string): boolean =>
  [...under].filter((one) => one.plugin === plugin).length >= MOST_WRITING;

export const keepsWords = (plugin: string, doc: string, holds: () => boolean): (() => void) => {
  holding.set(holds, { plugin, doc });
  return () => {
    holding.delete(holds);
  };
};

export const holdsWordsOf = (plugin: string, doc: string): boolean =>
  [...holding].some(([holds, of]) => of.plugin === plugin && of.doc === doc && holds());

export const writesIn = (docs: readonly string[]): Promise<unknown> | undefined => {
  const all = [...under].filter((one) => one.doc !== undefined && docs.includes(one.doc));
  return all.length ? Promise.allSettled(all.map((one) => one.work)) : undefined;
};

export const stillWriting = (): boolean => under.size > 0;

export const writesOf = (plugin: string): boolean =>
  [...under].some((one) => one.plugin === plugin);

/** A plugin may write again as soon as it is answered, and that is waited for too. */
export const writesEnded = async (plugin: string): Promise<void> => {
  while (writesOf(plugin))
    await Promise.allSettled(
      [...under].filter((one) => one.plugin === plugin).map((one) => one.work),
    );
};

/** From here on, a write refused and never made good counts as one the person would lose. */
export function followsLosses(): () => string[] {
  const mine = new Map<string, string>();
  lost = mine;
  return () => {
    if (lost === mine) lost = null;
    const held = [...holding].filter(([holds]) => holds()).map(([, of]) => of.plugin);
    const pending = [...under].map((one) => one.plugin);
    return [...new Set([...mine.values(), ...held, ...pending])];
  };
}
