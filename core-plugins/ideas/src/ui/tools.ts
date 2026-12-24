import { made, place } from "../../sdk/draw.ts";
import type { Words } from "../words/index.ts";
import { button } from "./dom.ts";
import { checkGlyph, fileGlyph } from "./icons.ts";

const named = (one: HTMLButtonElement, name: string) => {
  one.setAttribute("aria-label", name);
  one.title = name;
};

/** What can be done with a note, in its corner. An idea with no words can only go. */
export function noteTools(note: Element, actions: { file(): void; task(): void; drop(): void }) {
  const file = button("", actions.file);
  const task = button("", actions.task);
  const drop = button("×", actions.drop);
  const tools = made("span", { className: "tools" });

  // Drawn when it is first reached: a wall of hundreds opens without them.
  const reached = () => {
    if (file.childElementCount > 0) return;
    file.append(fileGlyph());
    task.append(checkGlyph());
  };
  note.addEventListener("pointerover", reached);
  note.addEventListener("focusin", reached);

  return {
    tools,
    update(words: Words, hasWords: boolean) {
      named(file, words.file);
      named(task, words.task);
      named(drop, words.drop);
      place(tools, hasWords ? [file, task, drop] : [drop]);
    },
  };
}
