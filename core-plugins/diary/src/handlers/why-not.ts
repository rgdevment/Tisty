import { saidOf } from "../../sdk/bridge.ts";
import { type Entry, isTooLong } from "../core/entry.ts";
import type { Words } from "../words/index.ts";

/** Why an entry was not kept, as a person reads it: in Tisty's words, save where they would mislead here. */
export function whyNot(problem: unknown, entry: Entry, words: Words): string {
  const own = isTooLong(entry) ? words.tooLong : words.lost;
  const said = saidOf(problem, {
    // Tisty tells it as a mistake of the plugin, and most often it is an entry past its measure.
    invalid: own,
    ...(isTooLong(entry) && { "too-big": words.tooLong }),
    // Tisty would say that it tries again by itself, as it does with its own pages.
    busy: words.busy,
    failed: words.lost,
  });
  return said ?? own;
}
