import { decline, saidOf } from "../../sdk/bridge.ts";
import { addToToday } from "../api/diary.ts";
import { inShort } from "../core/in-short.ts";
import type { Words } from "../words/index.ts";

/** Adds to today what was written in the quick capture, or tells Tisty why not in the person's language. */
export async function keepCapture(text: string, words: Words): Promise<void> {
  try {
    await addToToday({ text, note: false });
  } catch (problem) {
    const why = saidOf(problem, words.reasons) ?? words.lost;
    decline("unfit", { reason: inShort(why) ?? words.lost });
  }
}
