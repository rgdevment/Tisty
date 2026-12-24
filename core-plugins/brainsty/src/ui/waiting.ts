import { made, say } from "../../sdk/draw.ts";
import { t } from "../words/index.ts";
import { joining } from "./joining.ts";

// A wait this short is over before it is worth a word, in Tisty and here.
const QUIET_WAIT_MS = 300;

/** The same as Tisty shows over this view while it opens, and from the same moment, so nothing changes when it lets go. */
export function waiting() {
  const words = made("span");
  const one = made("p", { className: "waiting", role: "status" }, joining(), words);
  return (): HTMLElement => {
    // The clock of the page starts with the view, as the wait of Tisty does.
    one.style.animationDelay = `${Math.max(0, Math.round(QUIET_WAIT_MS - performance.now()))}ms`;
    say(words, t("brainstyReading"));
    return one;
  };
}
