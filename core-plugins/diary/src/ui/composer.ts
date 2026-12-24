import { made, name, say } from "../../sdk/draw.ts";
import { modKey } from "../../sdk/keys.ts";
import type { Draft } from "../core/draft.ts";
import { type Entry, leftAfter, NOTE_AT_MOST, onOneLine } from "../core/entry.ts";
import type { Words } from "../words/index.ts";
import { noteIcon, sendIcon } from "./icons.ts";

export interface Composer {
  readonly box: HTMLElement;
  setWords(words: Words): void;
  /** What is written and not sent, without the words on their way to the day. */
  draft(): Draft;
  show(draft: Draft): void;
  isSending(): boolean;
  /** Says why the draft is not kept, or takes it back when there is nothing to say. */
  setNotKept(why: string): void;
}

interface Actions {
  /** Keeps an entry, and gives back why it could not, or null when it is kept. */
  keep(entry: Entry): Promise<string | null>;
  /** Told at each change of what is written. */
  typed(): void;
  /** Told as an entry goes, and again once it is known what became of it. */
  sent(): void;
}

function parts() {
  const text = made("textarea", { rows: 1 });
  const stick = made("button", { type: "button", className: "stick" }, noteIcon());
  const send = made("button", { type: "button", className: "send" }, sendIcon());
  const trouble = made("p", { role: "alert", hidden: true });
  // Not a form: Tisty shows a plugin in a frame that may send none, so its button would do nothing.
  const box = made("div", {}, made("div", { className: "row" }, text, stick, send), trouble);
  return { box, text, stick, send, trouble };
}

// A word chosen with Enter or Escape on a Mac comes once composed, and only this old code tells it.
const isComposed = (event: KeyboardEvent): boolean => event.isComposing || event.keyCode === 229;

/** The place to write today: empty, written, being kept, or not kept and saying why. */
export function composer(first: Words, { keep, typed, sent: told }: Actions): Composer {
  const { box, text, stick, send, trouble } = parts();
  let words = first;
  let note = false;
  let keeping = false;
  let going = "";
  let whyNot = "";
  let notKept = "";
  let before = { whole: "", flat: "" };

  const draw = () => {
    text.placeholder = note ? words.note(NOTE_AT_MOST) : words.writing;
    text.ariaLabel = note ? words.stick : words.writing;
    if (note) text.maxLength = NOTE_AT_MOST;
    else text.removeAttribute("maxlength");
    stick.ariaPressed = String(note);
    name(stick, words.stick);
    name(send, words.keep);
    stick.ariaDisabled = String(keeping);
    send.disabled = keeping || !text.value.trim();
    say(trouble, whyNot || notKept);
    trouble.hidden = !(whyNot || notKept);
  };

  const writeNote = (on: boolean) => {
    // The words being kept would come back to the box, to be kept twice.
    if (keeping) return;
    note = on;
    if (note) {
      before = { whole: text.value, flat: onOneLine(text.value) };
      text.value = before.flat;
    } else if (text.value === before.flat) text.value = before.whole;
    draw();
    typed();
    text.focus();
  };

  const keepIt = async () => {
    const sent = text.value;
    if (!sent.trim() || keeping) return;
    keeping = true;
    going = sent;
    whyNot = "";
    draw();
    const kept = keep({ text: sent.trim(), note });
    told();
    const said = await kept;
    if (said === null) {
      text.value = leftAfter(sent, text.value);
      note = false;
    }
    whyNot = said ?? "";
    keeping = false;
    going = "";
    draw();
    told();
  };

  send.addEventListener("click", () => void keepIt());
  stick.addEventListener("click", () => writeNote(!note));
  text.addEventListener("input", () => {
    whyNot = "";
    draw();
    typed();
  });
  text.addEventListener("keydown", (event) => {
    if (isComposed(event)) return;
    if (event.key === "Escape" && note) writeNote(false);
    if (event.key !== "Enter" || !(note || modKey(event))) return;
    event.preventDefault();
    void keepIt();
  });

  draw();
  return {
    box,
    setWords(next) {
      words = next;
      draw();
    },
    draft() {
      const left = keeping ? leftAfter(going, text.value) : text.value;
      return left.trim() ? { text: left, note: note && !keeping } : null;
    },
    show(draft) {
      text.value = draft?.text ?? "";
      note = draft?.note ?? false;
      before = { whole: text.value, flat: text.value };
      draw();
    },
    isSending: () => keeping,
    setNotKept(why) {
      notKept = why;
      draw();
    },
  };
}
