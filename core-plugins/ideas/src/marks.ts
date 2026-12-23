import type { DocCard, IdeaMark, MarkedIdea } from "tisty-api";
import type { Note } from "./board";
import { filled, type Words } from "./words";

type Key = "wrong" | "obsolete" | "scratch" | "copy" | "moved" | "replaced";

const PLAIN: Readonly<Record<string, Key>> = {
  wrong: "wrong",
  obsolete: "obsolete",
  scratch: "scratch",
};

const POINTING: Readonly<Record<string, Key>> = {
  duplicate_of: "copy",
  moved: "moved",
  superseded: "replaced",
};

export const markOf = (marks: readonly MarkedIdea[], note: Note): MarkedIdea | undefined =>
  marks.find((one) => one.heading === note.heading && one.text === note.text);

export const markedBy = ({ via }: IdeaMark, words: Words): string =>
  via ? filled(words.markedBy, via) : words.marked;

export function countSaid(marks: readonly MarkedIdea[], words: Words): string {
  const via = marks[0]?.mark.via;
  const shared = via && marks.every((one) => one.mark.via === via) ? via : null;
  if (marks.length === 1) return shared ? filled(words.oneMarkedBy, shared) : words.oneMarked;
  return shared
    ? filled(filled(words.manyMarkedBy, marks.length), shared, "who")
    : filled(words.manyMarked, marks.length);
}

export const latestOf = (marks: readonly MarkedIdea[]): string | undefined =>
  marks
    .map((one) => one.mark.at)
    .sort((one, other) => one.localeCompare(other))
    .at(-1);

export function stamped(iso: string, language: string, now = new Date()): string {
  const at = new Date(iso);
  const time = new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" }).format(at);
  if (at.toDateString() === now.toDateString()) return time;
  const day = new Intl.DateTimeFormat(language, {
    weekday: "short",
    day: "numeric",
    month: "short",
  }).format(at);
  return `${day} ${time}`;
}

interface Pointed {
  readonly name: string;
  // The document to open, when it names one that is there.
  readonly doc?: string;
}

function pointed(
  instead: string,
  notes: readonly Note[],
  docs: readonly DocCard[],
  words: Words,
): Pointed {
  const cut = instead.indexOf("#");
  if (cut < 0) {
    const doc = docs.find((one) => one.id === instead);
    return doc ? { name: doc.title || words.untitled, doc: doc.id } : { name: words.gone };
  }
  const heading = instead.slice(cut + 1).trim();
  return { name: notes.find((one) => one.heading === heading)?.text ?? words.gone };
}

export interface Why {
  readonly before: string;
  readonly to?: Pointed;
  readonly after: string;
}

export function whyOf(
  { mark }: MarkedIdea,
  notes: readonly Note[],
  docs: readonly DocCard[],
  words: Words,
): Why {
  const reason = mark.reason ?? "";
  const points = POINTING[reason];
  if (points) {
    const [before, after = ""] = words[points].split("{{n}}");
    return { before, to: pointed(mark.instead ?? "", notes, docs, words), after };
  }
  const plain = PLAIN[reason];
  return { before: plain ? words[plain] : markedBy(mark, words), after: "" };
}
