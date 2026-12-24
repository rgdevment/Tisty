import type { Entry } from "./entry.ts";

/** What is written and not sent yet, or null when there is nothing. */
export type Draft = Entry | null;

/** The draft in what was kept, which may be anything. */
export function asDraft(kept: unknown): Draft {
  const { text, note } = (kept ?? {}) as Partial<Record<keyof Entry, unknown>>;
  return typeof text === "string" && text.trim() ? { text, note: note === true } : null;
}

export const isSame = (one: Draft, other: Draft): boolean =>
  one?.text === other?.text && one?.note === other?.note;

/**
 * What to show once `kept` was found where `known` was left, with `mine` on the screen: another page
 * of the diary wrote it meanwhile, and none of the two may be lost.
 */
export function woven(known: Draft, kept: Draft, mine: Draft): Draft {
  if (isSame(mine, known)) return kept;
  if (!kept || !mine || isSame(kept, known)) return mine;
  const goesOn = known !== null && mine.text.startsWith(known.text);
  const added = goesOn ? mine.text.slice(known.text.length) : `\n${mine.text}`;
  return { text: kept.text + added, note: mine.note };
}
