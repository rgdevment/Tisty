import type { DocCard, IdeaInstead, MarkedIdea, UiOpenArgs } from "tisty-api";
import type { Note } from "./board.ts";

const PLAIN = ["wrong", "obsolete", "scratch"] as const;
type Plain = (typeof PLAIN)[number];

const POINTING = { duplicate: "copy", moved: "moved", superseded: "replaced" } as const;
type Pointing = (typeof POINTING)[keyof typeof POINTING];

const plainIn = (reason: string): Plain | undefined => PLAIN.find((one) => one === reason);
const pointingIn = (reason: string): Pointing | undefined =>
  Object.hasOwn(POINTING, reason) ? POINTING[reason as keyof typeof POINTING] : undefined;

export const markOf = (marks: readonly MarkedIdea[], note: Note): MarkedIdea | undefined =>
  marks.find((one) => one.heading === note.heading && one.text === note.text);

/** Who left them all, when it was the same one. */
export function sharedVia(marks: readonly MarkedIdea[]): string | null {
  const via = marks[0]?.mark.via;
  return via && marks.every((one) => one.mark.via === via) ? via : null;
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

/** A task by its id: its title, or why there is none to say. */
export type Named = { readonly title: string } | "gone" | "unread";
export type Tasks = ReadonlyMap<string, Named>;

export const tasksIn = (marks: readonly MarkedIdea[]): readonly string[] =>
  marks
    .flatMap(({ mark: { reason, instead } }) =>
      pointingIn(reason ?? "") && instead?.kind === "task" ? [instead.id] : [],
    )
    .filter((one, at, all) => all.indexOf(one) === at);

export interface Known {
  readonly notes: readonly Note[];
  /** Null until the list has come: a document is said to be gone only by a list that lacks it. */
  readonly docs: readonly DocCard[] | null;
  /** Null when the person does not let it read them. */
  readonly tasks: Tasks | null;
}

/** What a mark points at: something with a name, or why it has none. */
export type Pointed =
  | { readonly name: string | null; readonly at?: UiOpenArgs }
  | "gone"
  | "coming"
  | "unread";

function pointed({ kind, id, heading }: IdeaInstead, { notes, docs, tasks }: Known): Pointed {
  if (heading !== null) {
    const note = notes.find((one) => one.heading === heading);
    return note ? { name: note.text } : "gone";
  }
  if (kind === "doc") {
    const doc = docs?.find((one) => one.id === id);
    if (doc) return { name: doc.title || null, at: { kind: "doc", id: doc.id } };
    return docs ? "gone" : "coming";
  }
  const task = tasks ? tasks.get(id) : "unread";
  if (task === undefined) return "coming";
  return typeof task === "string" ? task : { name: task.title, at: { kind: "task", id } };
}

export type Reason =
  | { readonly why: Plain }
  | { readonly why: Pointing; readonly to: Pointed }
  | { readonly why: null };

/** Why an idea was marked, as data: the words are put to it where it is drawn. */
export function reasonOf({ mark }: MarkedIdea, known: Known): Reason {
  const said = mark.reason ?? "";
  const points = pointingIn(said);
  if (points) return { why: points, to: mark.instead ? pointed(mark.instead, known) : "gone" };
  return { why: plainIn(said) ?? null };
}
