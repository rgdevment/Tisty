import { stored, useStored } from "./stored";

const aside = stored<Record<string, string>>("tisty.aside", (said) =>
  Object.fromEntries(
    Object.entries(said).filter((one): one is [string, string] => typeof one[1] === "string"),
  ),
);

export const setAside = (id: string, words: string): void => {
  aside.put({ ...aside.current(), [id]: words });
};

export const asideWords = (id: string): string | undefined => aside.current()[id];

export const letAsideGo = (id: string): void => {
  if (asideWords(id) === undefined) return;
  const { [id]: _, ...rest } = aside.current();
  aside.put(rest);
};

const NEXT = "\n";

/** Keeps words no save holds in a place of their own, where no save writes over them nor lets them go. */
export const setAsideToo = (id: string, words: string): void => {
  let free = id + NEXT;
  while (![undefined, words].includes(asideWords(free))) free += NEXT;
  setAside(free, words);
};

/** The person is done with these words, whatever a save kept or let go while they were asked. */
export const asideTaken = (id: string, words: string): void => {
  const all = aside.current();
  if (all[id] === words) {
    letAsideGo(id);
    return;
  }
  const behind: string[] = [];
  for (let at = id + NEXT; all[at] !== undefined; at += NEXT) behind.push(all[at]);
  if (!behind.includes(words)) return;
  const rest = Object.fromEntries(
    Object.entries(all).filter(([one]) => !one.startsWith(id + NEXT)),
  );
  let at = id;
  for (const one of behind) {
    if (one === words) continue;
    at += NEXT;
    rest[at] = one;
  }
  aside.put(rest);
};

export const asideForgotten = (id: string): void => {
  const all = Object.entries(aside.current());
  const rest = all.filter(([one]) => one !== id && !one.startsWith(id + NEXT));
  if (rest.length < all.length) aside.put(Object.fromEntries(rest));
};

/** The words to offer back, and whether a save refused them or the person left them in a block. */
export const useAside = (id: string): { words: string; refused: boolean } | undefined => {
  const kept = useStored(aside);
  const words = kept[id] ?? kept[id + NEXT];
  return words === undefined ? undefined : { words, refused: kept[id] !== undefined };
};
