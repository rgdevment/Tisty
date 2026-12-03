import type { DayAt } from "../diary";
import { modKey } from "./macKeys";

export type DayWent =
  | { kind: "day"; at: DayAt }
  | { kind: "dayKeep" }
  | { kind: "dayCancel" }
  | { kind: "unstick"; at: DayAt; note: number }
  | { kind: "strike"; at: DayAt; entry: number };

export const NOTE = 'blockquote.callout[data-callout="idea"]';

// What an agent signs opens with its minute and its name, `**2026-12-02 04:37** · name`, read as the core reads it.
const STAMP = /^.{4}-.{5} .{2}:.{2}$/;

export const signedEntries = (words: Element): HTMLElement[] =>
  Array.from(words.querySelectorAll<HTMLElement>(":scope > p")).filter((one) => {
    const first = one.firstChild;
    const stamp = first?.textContent ?? "";
    if (first?.nodeName !== "STRONG" || !STAMP.test(stamp)) return false;
    return /^ · \s*\S/.test((one.textContent ?? "").slice(stamp.length));
  });

// An entry runs, as the core cuts it, from its signature to the next one, the next note or the day's end.
export const entryBlocks = (entry: Element): Element[] => {
  const blocks = [entry];
  const words = entry.parentElement;
  const signed = new Set<Element>(words ? signedEntries(words) : []);
  for (let one = entry.nextElementSibling; one; one = one.nextElementSibling) {
    if (signed.has(one) || one.matches(`${NOTE}, .diary-closed`)) break;
    blocks.push(one);
  }
  return blocks;
};

const dayOf = (one: Element | null | undefined): DayAt | null => {
  const entry = one?.closest<HTMLElement>(".diary-entry[data-day][data-nth]");
  return entry ? { day: Number(entry.dataset.day), nth: Number(entry.dataset.nth) } : null;
};

// A day opens from its words; its date, its notes and what was closed on it keep their own press.
export const dayTouched = (target: Element): DayWent | null | undefined => {
  const at = dayOf(target);
  if (!at) return undefined;
  const elsewhere = `.diary-closed, .diary-box, .diary-box-bar, .entry-off, ${NOTE}`;
  return target.closest(".diary-words") && !target.closest(elsewhere) ? { kind: "day", at } : null;
};

export const dayPressed = (asked: HTMLElement): DayWent | null | undefined => {
  const kind = asked.dataset.asked;
  if (kind === "dayKeep" || kind === "dayCancel") return { kind };
  if (kind === "strike") return struckEntry(asked);
  if (kind !== "unstick") return undefined;
  const note = asked.closest(NOTE);
  const words = note?.parentElement;
  const at = dayOf(note);
  if (!note || !words || !at) return null;
  return {
    kind: "unstick",
    at,
    note: Array.from(words.querySelectorAll(`:scope > ${NOTE}`)).indexOf(note),
  };
};

const struckEntry = (asked: HTMLElement): DayWent | null => {
  const entry = asked.closest("p");
  const words = entry?.parentElement;
  const at = dayOf(entry);
  if (!entry || !words || !at) return null;
  const nth = signedEntries(words).indexOf(entry);
  return nth < 0 ? null : { kind: "strike", at, entry: nth };
};

export const boxKey = (event: KeyboardEvent): DayWent | null => {
  if (!(event.target as Element | null)?.closest?.(".diary-box")) return null;
  const keeping = event.key === "Enter" && modKey(event);
  if (event.key !== "Escape" && !keeping) return null;
  event.preventDefault();
  return { kind: keeping ? "dayKeep" : "dayCancel" };
};
