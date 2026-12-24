import { Transaction } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { inEditor, spanOf } from "./anchoring";

export const cameTo = (view: EditorView | undefined) => {
  if (!view) return;
  view.focus();
  view.dispatch({
    effects: EditorView.scrollIntoView(view.state.selection.main.head, { y: "center" }),
  });
};

/** Words that come whole into the Markdown view: from elsewhere, or put there by the person, whose Ctrl+Z takes them back. */
export const cameInto = (writing: EditorView, now: string, theirOwn = false) => {
  const kept = writing.state.sliceDoc();
  const theirsInItsLineEnds = now.replace(/\r?\n$/, "").replace(/\r?\n/g, writing.state.lineBreak);
  const span = spanOf(kept, theirsInItsLineEnds);
  const changes = {
    from: inEditor(kept, span.from),
    to: inEditor(kept, span.to),
    insert: span.insert,
  };
  if (changes.from === changes.to && !changes.insert) return null;
  const asOutside = { userEvent: "outside", annotations: Transaction.addToHistory.of(false) };
  writing.dispatch({ changes, ...(theirOwn ? { userEvent: "input" } : asOutside) });
  return { from: changes.from, to: changes.from + inEditor(span.insert, span.insert.length) };
};

export const caretTopIn = (writing: EditorView | undefined) => {
  if (typeof writing?.coordsAtPos !== "function") return undefined;
  return writing.coordsAtPos(writing.state.selection.main.head)?.top;
};

export const caretHeadIn = (writing: EditorView | undefined) => {
  const head = writing?.state.selection.main.head ?? 0;
  // Back to the text's own count, where a Windows line end takes two places.
  const ends = writing?.state.lineBreak === "\r\n" ? writing.state.doc.lineAt(head).number - 1 : 0;
  return head + ends;
};

export const openedAt = (editing: EditorView, text: string, caret: number, all: boolean) => {
  const length = editing.state.doc.length;
  editing.dispatch({
    selection: all
      ? { anchor: 0, head: length }
      : { anchor: Math.min(inEditor(text, caret), length) },
    scrollIntoView: caret > 0,
  });
};
