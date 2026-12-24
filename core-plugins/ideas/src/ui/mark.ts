import type { UiOpenArgs } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Words } from "../words/index.ts";
import { button } from "./dom.ts";
import type { Why } from "./saying.ts";

export interface Mark {
  /** Who marked it, for whoever points at its corner. */
  readonly by: string;
  readonly why: Why;
  /** What the assistant said of it, or nothing. */
  readonly said: string;
}

interface Actions {
  open(at: UiOpenArgs): void;
  drop(): void;
  unmark(): void;
}

/** What an assistant said of an idea, under its words. */
export function markStrip(actions: Actions) {
  const why = made("p", { className: "why" });
  const said = made("p", { className: "said" });
  const drop = button("", actions.drop, { className: "risky" });
  const unmark = button("", actions.unmark);
  const answers = made("span", {}, drop, unmark);
  const strip = made("div", { className: "mark" });
  let shown = "";

  const explain = ({ before, to, after }: Why) => {
    const now = JSON.stringify([before, to, after]);
    if (now === shown) return;
    shown = now;
    const at = to?.at;
    const name = to ? [at ? button(to.name, () => actions.open(at)) : to.name] : [];
    why.replaceChildren(made("span", { ariaHidden: "true" }, "◆ "), before, ...name, after);
  };

  return {
    strip,
    update(mark: Mark, words: Words, reading: boolean) {
      explain(mark.why);
      say(said, mark.said);
      say(drop, words.dropIt);
      say(unmark, words.unmark);
      place(strip, [why, mark.said ? said : null, reading ? null : answers]);
    },
  };
}
