import type { DocCard, IdeaMark, MarkedIdea, UiOpenArgs } from "tisty-api";
import type { Note } from "./board";
import { filled, type Words } from "./words";

type Key = "wrong" | "obsolete" | "scratch";
type Points = "copy" | "moved" | "replaced";

const PLAIN: Readonly<Record<string, Key>> = {
  wrong: "wrong",
  obsolete: "obsolete",
  scratch: "scratch",
};

const POINTING: Readonly<Record<string, Points>> = {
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

const TASK = /^[0-9A-HJKMNP-TV-Z]{26}$/i;

// A task by its id: its title, or why there is none to say.
export type Named = { readonly title: string } | "gone" | "unread";
export type Tasks = ReadonlyMap<string, Named>;

export const tasksIn = (marks: readonly MarkedIdea[]): readonly string[] =>
  marks
    .map(({ mark }) => (POINTING[mark.reason ?? ""] && mark.instead) || "")
    .filter((one, at, all) => TASK.test(one) && all.indexOf(one) === at);

export interface Known {
  readonly notes: readonly Note[];
  // Null until the list has come: a document is said to be gone only by a list that lacks it.
  readonly docs: readonly DocCard[] | null;
  // Null when the person does not let it read them.
  readonly tasks: Tasks | null;
}

interface Pointed {
  readonly name: string;
  readonly at?: UiOpenArgs;
}

const COMING: Pointed = { name: "…" };

// Nothing when it is a task that could not be read.
function pointed(
  instead: string,
  { notes, docs, tasks }: Known,
  words: Words,
): Pointed | undefined {
  const cut = instead.indexOf("#");
  if (cut >= 0) {
    const heading = instead.slice(cut + 1).trim();
    return { name: notes.find((one) => one.heading === heading)?.text ?? words.gone };
  }
  const doc = docs?.find((one) => one.id === instead);
  if (doc) return { name: doc.title || words.untitled, at: { kind: "doc", id: doc.id } };
  if (!TASK.test(instead)) return docs ? { name: words.gone } : COMING;
  const task = tasks ? tasks.get(instead) : "unread";
  if (task === "unread") return undefined;
  if (task === "gone") return { name: words.gone };
  return task ? { name: task.title, at: { kind: "task", id: instead } } : COMING;
}

export interface Why {
  readonly before: string;
  readonly to?: Pointed;
  readonly after: string;
}

export function whyOf({ mark }: MarkedIdea, known: Known, words: Words): Why {
  const reason = mark.reason ?? "";
  const points = POINTING[reason];
  if (points) {
    const to = pointed(mark.instead ?? "", known, words);
    if (!to) return { before: words[`${points}Task`], after: "" };
    const [before, after = ""] = words[points].split("{{n}}");
    return { before, to, after };
  }
  const plain = PLAIN[reason];
  return { before: plain ? words[plain] : markedBy(mark, words), after: "" };
}
