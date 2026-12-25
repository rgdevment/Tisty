import type { UiOpenArgs } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Note } from "../core/board.ts";
import { filled, type Words } from "../words/index.ts";
import { button } from "./dom.ts";

export const SENT_FOR_MS = 8_000;
export const KEPT_FOR_MS = 1_500;

export interface Sent {
  readonly text: string;
  /** Where it went, and what the button that opens it says. */
  readonly there?: { readonly action: string; readonly at: UiOpenArgs };
}

type Made = { readonly id: string; readonly title: string | null };

export const asTask = (words: Words, made: Made, note: Note): Sent => ({
  text: filled(words.madeTask, made.title || note.text),
  there: { action: words.seeTask, at: { kind: "task", id: made.id } },
});

export const asFiled = (words: Words, made: Made, where: string): Sent => ({
  text: filled(words.filedIn, where),
  there: { action: words.openDoc, at: { kind: "doc", id: made.id } },
});

/** A notice that goes by itself, sooner only when another takes its place. */
export function notice(changed: () => void) {
  let now: Sent | null = null;
  let fading: ReturnType<typeof setTimeout> | undefined;
  const put = (next: Sent | null) => {
    now = next;
    changed();
  };
  return {
    now: () => now,
    tell(next: Sent, forMs = SENT_FOR_MS) {
      clearTimeout(fading);
      fading = setTimeout(() => put(null), forMs);
      put(next);
    },
  };
}

export function noticeLine(open: (at: UiOpenArgs) => void) {
  let at: UiOpenArgs | null = null;
  const words = made("span");
  const action = button("", () => at && open(at));
  const line = made("p", { className: "sent", role: "status" });
  return {
    line,
    update({ text, there }: Sent) {
      at = there?.at ?? null;
      say(words, text);
      if (there) say(action, there.action);
      place(line, [words, there ? action : null]);
    },
  };
}
