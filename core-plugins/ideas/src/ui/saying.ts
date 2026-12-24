import type { IdeaMark, MarkedIdea, UiOpenArgs } from "tisty-api";
import { type Known, type Pointed, reasonOf, sharedVia } from "../core/marks.ts";
import { filled, type Words } from "../words/index.ts";

export const markedBy = ({ via }: IdeaMark, words: Words): string =>
  via ? filled(words.markedBy, via) : words.marked;

export function countSaid(marks: readonly MarkedIdea[], words: Words): string {
  const via = sharedVia(marks);
  if (marks.length === 1) return via ? filled(words.oneMarkedBy, via) : words.oneMarked;
  return via
    ? filled(filled(words.manyMarkedBy, marks.length), via, "who")
    : filled(words.manyMarked, marks.length);
}

/** A sentence with a name in the middle, which opens when it leads somewhere. */
export interface Why {
  readonly before: string;
  readonly to?: { readonly name: string; readonly at?: UiOpenArgs };
  readonly after: string;
}

function nameOf(to: Exclude<Pointed, "unread">, words: Words): NonNullable<Why["to"]> {
  if (to === "gone") return { name: words.gone };
  if (to === "coming") return { name: "…" };
  return { ...to, name: to.name ?? words.untitled };
}

export function whyOf(marked: MarkedIdea, known: Known, words: Words): Why {
  const reason = reasonOf(marked, known);
  if (reason.why === null) return { before: markedBy(marked.mark, words), after: "" };
  if (!("to" in reason)) return { before: words[reason.why], after: "" };
  if (reason.to === "unread") return { before: words[`${reason.why}Task`], after: "" };
  const [before = "", after = ""] = words[reason.why].split("{{n}}");
  return { before, to: nameOf(reason.to, words), after };
}
