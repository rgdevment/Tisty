import { made, name, say } from "../../sdk/draw.ts";
import { modKey } from "../../sdk/keys.ts";
import { type Entry, leftAfter, NOTE_AT_MOST, onOneLine } from "../core/entry.ts";
import type { Words } from "../words/index.ts";
import { noteIcon, sendIcon } from "./icons.ts";

export interface Composer {
  readonly box: HTMLElement;
  setWords(words: Words): void;
}

interface Actions {
  /** Keeps an entry, and gives back why it could not, or null when it is kept. */
  keep(entry: Entry): Promise<string | null>;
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
export function composer(first: Words, { keep }: Actions): Composer {
  const { box, text, stick, send, trouble } = parts();
  let words = first;
  let note = false;
  let keeping = false;
  let before = { whole: "", flat: "" };

  const draw = () => {
    text.placeholder = note ? words.note(NOTE_AT_MOST) : words.writing;
    text.ariaLabel = note ? words.stick : words.writing;
    stick.ariaPressed = String(note);
    name(stick, words.stick);
    name(send, words.keep);
    stick.ariaDisabled = String(keeping);
    send.disabled = keeping || !text.value.trim();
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
    text.focus();
  };

  const keepIt = async () => {
    const sent = text.value;
    if (!sent.trim() || keeping) return;
    keeping = true;
    trouble.hidden = true;
    draw();
    const whyNot = await keep({ text: sent.trim(), note });
    if (whyNot === null) {
      text.value = leftAfter(sent, text.value);
      note = false;
    }
    say(trouble, whyNot ?? "");
    trouble.hidden = whyNot === null;
    keeping = false;
    draw();
  };

  send.addEventListener("click", () => void keepIt());
  stick.addEventListener("click", () => writeNote(!note));
  text.addEventListener("input", draw);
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
  };
}
