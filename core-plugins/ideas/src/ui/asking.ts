import { made, say } from "../../sdk/draw.ts";
import type { Note } from "../core/board.ts";
import { filled, type Words } from "../words/index.ts";
import { dialog } from "./dialog.ts";
import { button } from "./dom.ts";

/** Asks before many ideas are deleted at once, naming them. */
export function asking(actions: { close(): void; drop(): void }) {
  const { box, title } = dialog(actions.close);
  const list = made("ul", { className: "listed" });
  const cancel = button("", actions.close);
  const drop = button("", actions.drop, { className: "risky" });
  box.append(list, made("div", { className: "answers" }, cancel, drop));
  return {
    box,
    update(notes: readonly Note[], words: Words) {
      say(title, filled(words.sure, notes.length));
      say(cancel, words.cancel);
      say(drop, filled(words.dropAll, notes.length));
      list.replaceChildren(...notes.map(({ text }) => made("li", {}, "«", text, "»")));
    },
  };
}
