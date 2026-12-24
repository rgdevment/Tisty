import { decline } from "../../sdk/bridge.ts";
import { addToToday } from "../api/diary.ts";
import { inShort } from "../core/in-short.ts";
import type { Words } from "../words/index.ts";
import { whyNot } from "./why-not.ts";

/** Adds to today what was written in the quick capture, or tells Tisty why not in the person's language. */
export async function keepCapture(text: string, words: Words): Promise<void> {
  const entry = { text, note: false };
  try {
    await addToToday(entry);
  } catch (problem) {
    decline("unfit", { reason: inShort(whyNot(problem, entry, words)) ?? words.lost });
  }
}
