import { NOTE, SEND } from "./icons";
import { type Words, whyNot } from "./words";

export const NOTE_AT_MOST = 140;

export interface Written {
  readonly text: string;
  readonly note: boolean;
}

export interface Composer {
  readonly box: HTMLElement;
  say(words: Words): void;
}

const NAMESPACE = "http://www.w3.org/2000/svg";

function drawn(paths: readonly string[]): SVGSVGElement {
  const picture = document.createElementNS(NAMESPACE, "svg");
  picture.setAttribute("viewBox", "0 0 24 24");
  picture.setAttribute("aria-hidden", "true");
  for (const path of paths) {
    const line = document.createElementNS(NAMESPACE, "path");
    line.setAttribute("d", path);
    picture.append(line);
  }
  return picture;
}

const button = (look: "stick" | "send", paths: readonly string[]): HTMLButtonElement => {
  const made = document.createElement("button");
  made.type = "button";
  made.className = look;
  made.append(drawn(paths));
  return made;
};

const named = (one: HTMLElement, said: string) => {
  one.title = said;
  one.setAttribute("aria-label", said);
};

const onMac = (): boolean => /mac/i.test(navigator.userAgent);

export function composer(first: Words, keep: (written: Written) => Promise<unknown>): Composer {
  // Not a form: Tisty shows a plugin in a frame that may send none, so its button would do nothing.
  const box = document.createElement("div");
  const text = document.createElement("textarea");
  const stick = button("stick", NOTE);
  const send = button("send", SEND);
  const trouble = document.createElement("p");
  let words = first;
  let note = false;
  let keeping = false;
  let laid = { whole: "", flat: "" };

  text.rows = 1;
  trouble.setAttribute("role", "alert");
  trouble.hidden = true;

  const drawAll = () => {
    const asks = note ? words.note.replace("{{most}}", String(NOTE_AT_MOST)) : words.writing;
    text.placeholder = asks;
    text.setAttribute("aria-label", note ? words.stick : words.writing);
    if (note) text.maxLength = NOTE_AT_MOST;
    else text.removeAttribute("maxlength");
    stick.setAttribute("aria-pressed", String(note));
    named(stick, words.stick);
    named(send, words.keep);
    send.disabled = keeping || !text.value.trim();
  };

  const turn = (to: boolean) => {
    note = to;
    if (note) {
      laid = { whole: text.value, flat: text.value.replace(/\s*\n\s*/g, " ") };
      text.value = laid.flat;
    } else if (text.value === laid.flat) text.value = laid.whole;
    drawAll();
    text.focus();
  };

  const kept = async () => {
    const sent = text.value;
    const said = sent.trim();
    if (!said || keeping) return;
    keeping = true;
    trouble.hidden = true;
    drawAll();
    try {
      await keep({ text: said, note });
      if (text.value.startsWith(sent)) text.value = text.value.slice(sent.length).trimStart();
      note = false;
    } catch (problem) {
      trouble.textContent = whyNot(words, problem);
      trouble.hidden = false;
    } finally {
      keeping = false;
      drawAll();
    }
  };

  send.addEventListener("click", () => void kept());
  text.addEventListener("input", drawAll);
  text.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && note) turn(false);
    if (event.key !== "Enter" || event.isComposing) return;
    if (!note && !(onMac() ? event.metaKey : event.ctrlKey)) return;
    event.preventDefault();
    void kept();
  });
  stick.addEventListener("click", () => turn(!note));

  const row = document.createElement("div");
  row.className = "row";
  row.append(text, stick, send);
  box.append(row, trouble);
  drawAll();
  return {
    box,
    say(said) {
      words = said;
      drawAll();
    },
  };
}
