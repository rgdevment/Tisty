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

function button(look: "stick" | "send", icon: SVGSVGElement): HTMLButtonElement {
  const made = document.createElement("button");
  made.type = "button";
  made.className = look;
  made.append(icon);
  return made;
}

function name(one: HTMLElement, said: string) {
  one.title = said;
  one.setAttribute("aria-label", said);
}

function parts() {
  // Not a form: Tisty shows a plugin in a frame that may send none, so its button would do nothing.
  const box = document.createElement("div");
  const row = document.createElement("div");
  const text = document.createElement("textarea");
  const stick = button("stick", noteIcon());
  const send = button("send", sendIcon());
  const trouble = document.createElement("p");
  row.className = "row";
  text.rows = 1;
  trouble.setAttribute("role", "alert");
  trouble.hidden = true;
  row.append(text, stick, send);
  box.append(row, trouble);
  return { box, text, stick, send, trouble };
}

const onMac = (): boolean => /mac/i.test(navigator.userAgent);

/** The place to write today: empty, written, being kept, or not kept and saying why. */
export function composer(first: Words, { keep }: Actions): Composer {
  const { box, text, stick, send, trouble } = parts();
  let words = first;
  let note = false;
  let keeping = false;
  let before = { whole: "", flat: "" };

  const draw = () => {
    text.placeholder = note ? words.note(NOTE_AT_MOST) : words.writing;
    text.setAttribute("aria-label", note ? words.stick : words.writing);
    stick.setAttribute("aria-pressed", String(note));
    name(stick, words.stick);
    name(send, words.keep);
    send.disabled = keeping || !text.value.trim();
  };

  const writeNote = (on: boolean) => {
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
    trouble.textContent = whyNot;
    trouble.hidden = whyNot === null;
    keeping = false;
    draw();
  };

  send.addEventListener("click", () => void keepIt());
  stick.addEventListener("click", () => writeNote(!note));
  text.addEventListener("input", draw);
  text.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && note) writeNote(false);
    if (event.key !== "Enter" || event.isComposing) return;
    if (!note && !(onMac() ? event.metaKey : event.ctrlKey)) return;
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
