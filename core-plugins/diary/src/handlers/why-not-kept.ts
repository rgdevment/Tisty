import { Refused } from "../../sdk/bridge.ts";
import type { Words } from "../words/index.ts";

/** Why the draft stays only on the screen, or nothing when it is kept. */
export function whyNotKept(problem: unknown, words: Words): string {
  const why = problem instanceof Refused ? problem.why : undefined;
  // Who took the permission back knows, and needs no reminder at each pause.
  if (problem === null || why === "denied") return "";
  return why === "invalid" || why === "full" ? words.draftTooLong : words.draftLost;
}
