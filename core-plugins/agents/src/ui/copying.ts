import { each, made, place, say } from "../../sdk/draw.ts";
import { assistantNamed } from "../core/assistants.ts";
import type { CardRead } from "../core/card.ts";
import { unfronted } from "../core/front.ts";
import type { Speech, Word } from "../words/index.ts";
import type { Now, With } from "./actions.ts";
import { button } from "./parts.ts";

/** Takes a rule for everyone to the assistants that keep theirs elsewhere. */
export function copying({ act, redraw }: With) {
  let said: ((words: Speech) => string) | null = null;
  let shown: CardRead | null = null;
  const tells = (one: typeof said) => {
    said = one;
    redraw();
  };
  const copies = (done: Word) => async () => {
    const text = unfronted(shown?.body ?? "").trim();
    if (text && (await act.copyText(text))) tells(({ t }) => t(done));
  };
  const adding = each(
    (to: string) => to,
    (to) => {
      const add = async () => {
        const done = await act.copyRule(to);
        tells(done ? ({ fill }) => fill("agentCopiedToRule", assistantNamed(to)) : null);
      };
      const adds = button("action", () => void add(), "copy");
      return (_, { busy, words }: Now) =>
        adds.draw({ label: words.fill("agentCopyToRule", assistantNamed(to)), disabled: busy });
    },
  );
  const forCursor = button("action", copies("agentCopiedForCursor"), "copy");
  const itsText = button("action", copies("agentCopiedText"), "copy");
  const buttons = made("div", { className: "actions" });
  const done = made("p", { role: "status" });
  const one = made("div", { className: "copying" });

  return (now: Now): HTMLElement | null => {
    const { read, rights, words } = now;
    const { doc } = read;
    shown = read;
    if (doc.kind !== "rule" || doc.level !== "global") return null;
    const to = rights.spread ? doc.copyTo : [];
    const isFronted = doc.places.some((place) => place.state.kind === "fronted");
    const all = [
      ...adding(to, now),
      rights.copy && doc.clipboard && read.body !== null
        ? forCursor.draw({ label: words.t("agentCopyForCursor") })
        : null,
      rights.copy && isFronted && read.body !== null
        ? itsText.draw({ label: words.t("agentCopyText") })
        : null,
    ];
    if (all.every((shows) => shows === null)) return null;
    place(buttons, all);
    if (said) say(done, said(words));
    place(one, [buttons, said && done]);
    return one;
  };
}
