import { isPlacing, made, say } from "../../sdk/draw.ts";
import { IDEA_AT_MOST } from "../core/board.ts";
import { flag } from "./dom.ts";
import { MOVE_SHORTCUTS } from "./moving.ts";

const LEFT_FROM = 40;

interface Writing {
  /** After each key, before anything is done with the words. */
  typed(): void;
  write(text: string): void;
  leave(text: string): void;
}

/** Where the words of an idea are written, and how many more fit once few do. */
export function writing(first: string, { typed, write, leave }: Writing) {
  let was = first;
  let told = first;
  const box = made("textarea", {
    className: "words",
    maxLength: IDEA_AT_MOST,
    defaultValue: first,
  });
  box.setAttribute("aria-keyshortcuts", MOVE_SHORTCUTS);
  const left = made("span", { className: "left" });
  left.setAttribute("aria-live", "polite");

  box.addEventListener("input", () => {
    const said = box.value.trim();
    // Any write to it ends an undo step, so each key is one of its own.
    box.defaultValue = box.value;
    typed();
    if (!said || said === told) return;
    told = said;
    write(said);
  });
  box.addEventListener("blur", () => {
    if (!isPlacing()) leave(box.value.trim());
  });

  return {
    box,
    /** How many more characters fit, or nothing while there are plenty. */
    left() {
      const free = IDEA_AT_MOST - box.value.length;
      say(left, String(free));
      flag(left, "none", free <= 0);
      return free <= LEFT_FROM ? left : null;
    },
    update(text: string, label: string) {
      if (text !== was && text !== told) {
        told = text;
        box.value = text;
      }
      was = text;
      box.rows = Math.max(3, text.split("\n").length + 1);
      box.setAttribute("aria-label", label);
    },
  };
}
