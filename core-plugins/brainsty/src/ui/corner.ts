import { made, place, say } from "../../sdk/draw.ts";
import { fill } from "../words/index.ts";
import type { Motions } from "./graph/living.ts";
import type { Hands } from "./hands.ts";
import { type Key, legendPanel } from "./legend.ts";

const MEASURED_EVERY_MS = 1000;

export interface Corner extends Key {
  readonly costShown: boolean;
}

/** The legend, and beside it what a frame costs while that is shown. */
export function cornerPanel(
  hands: Pick<Hands, "kept" | "keep">,
  cost: () => { ms: number; fps: number },
  turn: (motions: Motions) => void,
) {
  const drawLegend = legendPanel(hands, turn);
  const said = made("p", { className: "cost floating" });
  const element = made("div", { className: "corner" });
  let measuring: ReturnType<typeof setInterval> | undefined;

  const measure = () => {
    const { ms, fps } = cost();
    say(said, fill("brainstyCost", ms.toFixed(2), Math.round(fps).toString()));
  };
  const stop = () => {
    clearInterval(measuring);
    measuring = undefined;
  };
  return {
    draw({ costShown, ...key }: Corner): HTMLElement {
      if (!costShown) stop();
      else if (measuring === undefined) {
        measure();
        measuring = setInterval(measure, MEASURED_EVERY_MS);
      }
      place(element, [drawLegend(key), costShown ? said : null]);
      return element;
    },
    close: stop,
  };
}
