import type { HookEntry } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import { hookAgentNamed } from "../core/assistants.ts";
import type { Now, With } from "./actions.ts";
import { button } from "./parts.ts";
import { originalSaid } from "./saying/hooks.ts";
import { placeSaid } from "./saying/places.ts";

/** The entry a hook came from in an assistant's own file, and what can be done with it. */
export function hookEntry(first: HookEntry, { act }: With) {
  let entry = first;
  const [back, take, yes, no] = [
    button("link", () => void act.setEntry(entry, "return")),
    button("action", () => void act.setEntry(entry, "take")),
    button("action", () => void act.setEntry(entry, "return")),
    button("action", () => void act.setEntry(entry, "forget")),
  ];
  const at = made("dt", { className: "unseen" });
  const about = made("span");
  const said = made("p");
  const ask = made("p");
  const buttons = made("div", { className: "actions" });
  const value = made("dd");
  const one = made("div", {}, at, value);

  return (now: HookEntry, { rights, busy, words }: Now): HTMLElement | null => {
    const { t, fill } = words;
    entry = now;
    const told = originalSaid(now, words);
    if (!told) return null;
    const { state } = now;
    const named = hookAgentNamed(now.agent);
    const isOffered = rights.hooks && state === "offer";
    const isAsked = rights.hooks && state === "left-out";
    const draw = (which: typeof back, label: string) => which.draw({ label, disabled: busy });
    one.className = state === "offer" || state === "left-out" ? "entry asked" : "entry";
    say(at, placeSaid(now.path));
    say(about, `${told} `);
    place(said, [
      about,
      rights.hooks && state === "taken" ? draw(back, t("agentHookOriginalTakenBack")) : null,
    ]);
    say(ask, fill("agentHookOriginalPutBackAsk", named));
    place(buttons, [
      isOffered ? draw(take, fill("agentHookOriginalTake", named)) : null,
      isAsked ? draw(yes, t("agentHookOriginalPutBackYes")) : null,
      isAsked ? draw(no, t("agentHookOriginalPutBackNo")) : null,
    ]);
    place(value, [said, isAsked ? ask : null, isOffered || isAsked ? buttons : null]);
    return one;
  };
}
