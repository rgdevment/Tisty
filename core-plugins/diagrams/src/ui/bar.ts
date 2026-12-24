import { made } from "../../sdk/draw.ts";
import type { Words } from "../words/index.ts";

const TOLD_MS = 2_500;
// A longer sentence stays for as long as it takes to read.
const LETTER_MS = 70;

interface Actions {
  exportFrom(button: HTMLButtonElement): void;
  /** Opens the diagram's window, or null where Tisty opens none. */
  readonly open: (() => void) | null;
}

export interface Bar {
  readonly box: HTMLElement;
  setWords(words: Words): void;
  /** Says something beside the buttons, for a little while. */
  tell(said: string): void;
}

/** The buttons over a drawing. */
export function barWith({ exportFrom, open }: Actions): Bar {
  const said = made("output");
  const exporting = made("button", { type: "button", ariaHasPopup: "menu" });
  exporting.addEventListener("click", () => exportFrom(exporting));
  const opening = open && made("button", { type: "button", onclick: open });
  let telling: ReturnType<typeof setTimeout> | undefined;
  return {
    box: made("div", { className: "diagram-bar" }, said, exporting, ...(opening ? [opening] : [])),
    setWords(words) {
      exporting.textContent = words.export;
      if (opening) opening.textContent = words.open;
    },
    tell(what) {
      said.textContent = what;
      clearTimeout(telling);
      telling = setTimeout(
        () => said.replaceChildren(),
        Math.max(TOLD_MS, what.length * LETTER_MS),
      );
    },
  };
}
