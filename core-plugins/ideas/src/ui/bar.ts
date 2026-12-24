import type { MarkedIdea } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import { latestOf, stamped } from "../core/marks.ts";
import { filled } from "../words/index.ts";
import { button } from "./dom.ts";
import { countSaid } from "./saying.ts";
import type { Shared } from "./sticky.ts";

/** How many ideas an assistant marked, with what to do about them all. */
export function marksBar(actions: { drop(): void; unmark(): void }) {
  const said = new Text();
  const who = made("span", { className: "who" }, made("span", { ariaHidden: "true" }, "◆ "), said);
  const at = made("span", { className: "at" });
  const drop = button("", actions.drop, { className: "risky" });
  const unmark = button("", actions.unmark);
  const bar = made("div", { className: "bar" });
  return {
    bar,
    update(marks: readonly MarkedIdea[], many: number, { words, language, reading }: Shared) {
      const latest = latestOf(marks);
      said.data = countSaid(marks, words);
      if (latest) say(at, stamped(latest, language));
      say(drop, many === 1 ? words.dropIt : filled(words.dropAll, many));
      say(unmark, many === 1 ? words.unmark : filled(words.unmarkAll, many));
      place(bar, [who, latest ? at : null, reading ? null : drop, reading ? null : unmark]);
    },
  };
}
