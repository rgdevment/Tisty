import type { CompletionContext, CompletionResult } from "@codemirror/autocomplete";
import type { EditorState } from "@codemirror/state";

export type FrontKey = {
  readonly key: string;
  readonly hint: string;
};

const KEYED = /^([A-Za-z][\w-]*):/;
const TYPED = /^[A-Za-z][\w-]*$|^$/;

export const frontSpan = (state: EditorState): { from: number; to: number } | null => {
  const doc = state.doc;
  if (doc.lines < 2 || doc.line(1).text.replace(/^﻿/, "").trimEnd() !== "---") return null;
  for (let n = 2; n <= doc.lines; n++) {
    if (/^(---|\.\.\.)$/.test(doc.line(n).text.trimEnd()))
      return { from: doc.line(2).from, to: doc.line(n).from };
  }
  return null;
};

const keysIn = (state: EditorState, span: { from: number; to: number }): Set<string> => {
  const keys = new Set<string>();
  for (const line of state.sliceDoc(span.from, span.to).split("\n")) {
    const found = KEYED.exec(line);
    if (found) keys.add(found[1].toLowerCase());
  }
  return keys;
};

export const fronting =
  (fronts: () => readonly FrontKey[] | undefined) =>
  (context: CompletionContext): CompletionResult | null => {
    const asked = fronts() ?? [];
    if (asked.length === 0) return null;
    const span = frontSpan(context.state);
    if (!span || context.pos < span.from || context.pos > span.to) return null;
    const line = context.state.doc.lineAt(context.pos);
    const typed = context.state.sliceDoc(line.from, context.pos);
    if (!TYPED.test(typed)) return null;
    if (typed === "" && !context.explicit && line.text.trim() !== "") return null;
    const had = keysIn(context.state, span);
    const missing = asked.filter((one) => !had.has(one.key.toLowerCase()));
    if (missing.length === 0) return null;
    return {
      from: line.from,
      to: context.pos,
      options: missing.map((one) => ({
        label: one.key,
        detail: one.hint,
        apply: `${one.key}: `,
        type: "property",
      })),
    };
  };
