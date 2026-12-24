import { Refused, saidOf } from "../../sdk/bridge.ts";
import type { Words } from "../words/index.ts";

/** Why an entry was not kept, as a person reads it: in Tisty's words, save where they would mislead here. */
export function whyNot(problem: unknown, words: Words): string {
  if (!(problem instanceof Refused)) return words.lost;
  switch (problem.why) {
    // Tisty tells it as a mistake of the plugin, and it is a note past its measure.
    case "invalid":
      return words.tooLong;
    // Tisty would say that it tries again by itself, as it does with its own pages.
    case "busy":
      return words.busy;
    case "too-big":
      return saidOf(problem) ?? words.tooLong;
    case "failed":
      return words.lost;
    default:
      return saidOf(problem) ?? words.lost;
  }
}
