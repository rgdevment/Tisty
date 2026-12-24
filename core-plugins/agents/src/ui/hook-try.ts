import type { HookEvent, HookTried } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Distro } from "../core/hook-rules.ts";
import type { Now, With } from "./actions.ts";
import { button } from "./parts.ts";
import { triedSaid } from "./saying/hooks.ts";

/** Runs a hook once, and tells how it ended. */
export function hookTry(distro: Distro | undefined, { act, redraw }: With) {
  let tried: HookTried | null = null;
  const heard = (ended: HookTried) => {
    tried = ended;
    redraw();
  };
  const run = button("action", () => act.tryHook(heard, distro));
  const ended = made("p", { className: "about" });
  const error = made("pre", { className: "scroller" });
  const cut = made("p");
  const path = made("p");
  const told = made("div", { role: "status" });
  const one = made("div", { className: "try" });

  return (event: HookEvent, { busy, words }: Now): HTMLElement => {
    const { t, fill } = words;
    if (tried) {
      const { tookMs } = tried;
      const took = tookMs === null ? "" : ` · ${fill("agentHookTriedTook", String(tookMs))}`;
      say(ended, triedSaid(tried, event, distro, words) + took);
      say(error, tried.error?.text ?? "");
      say(cut, t("agentHookTriedCut"));
      say(path, t("agentHookTriedPath"));
      place(told, [ended, tried.error?.text ? error : null, tried.error?.cut ? cut : null, path]);
    }
    place(one, [run.draw({ label: t("agentHookTry"), disabled: busy }), tried && told]);
    return one;
  };
}
