import { syntaxTree } from "@codemirror/language";
import type { EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { type CalloutKind, calloutOf, recalled, unquoted } from "../callouts";
import { calledSections } from "./seeing";

export type CalloutAct = CalloutKind | "unquote" | "drop";

export { CALLOUT_ASKED } from "./seeing";

const quoteAt = (state: EditorState, at: number) => {
  let found: { from: number; to: number } | null = null;
  for (const side of [1, -1] as const) {
    for (let one = syntaxTree(state).resolveInner(at, side); one.parent; one = one.parent)
      if (one.name === "Blockquote") found = { from: one.from, to: one.to };
    if (found) return found;
  }
  return null;
};

const colonAt = (state: EditorState, at: number) =>
  calledSections(state)
    .filter((one) => one.from <= at && at <= one.to)
    .sort((a, b) => b.from - a.from)[0] ?? null;

const calledIn = (state: EditorState, found: { from: number; to: number } | null) => {
  if (!found) return null;
  const from = state.doc.lineAt(found.from).from;
  const kind = calloutOf(state.sliceDoc(from, found.to));
  return kind ? { from, to: found.to, kind } : null;
};

export const calloutAt = (state: EditorState) => {
  const { head } = state.selection.main;
  return calledIn(state, quoteAt(state, head)) ?? calledIn(state, colonAt(state, head));
};

const dropped = (state: EditorState, from: number, to: number) => {
  const after = /^\r?\n(?:[ \t]*\r?\n)?/.exec(state.sliceDoc(to, to + 4))?.[0] ?? "";
  return { from, to: to + after.length, insert: "" };
};

export const calloutActed = (view: EditorView, act: CalloutAct): boolean => {
  const here = calloutAt(view.state);
  if (!here) return false;
  const said = view.state.sliceDoc(here.from, here.to);
  const next = act === "drop" ? "" : act === "unquote" ? unquoted(said) : recalled(said, act);
  if (next === null || next === said) return false;
  const changes =
    act === "drop"
      ? dropped(view.state, here.from, here.to)
      : { from: here.from, to: here.to, insert: next };
  view.dispatch({ changes, selection: { anchor: here.from }, userEvent: "input.callout" });
  view.focus();
  return true;
};
