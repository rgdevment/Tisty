import { made, say } from "../../sdk/draw.ts";
import { t } from "../words/index.ts";
import { joining } from "./joining.ts";

/** The same as Tisty shows over this view while it opens, so nothing changes when it lets go. */
export function waiting() {
  const words = made("span");
  const one = made("p", { className: "waiting", role: "status" }, joining(), words);
  return (): HTMLElement => {
    say(words, t("brainstyReading"));
    return one;
  };
}
