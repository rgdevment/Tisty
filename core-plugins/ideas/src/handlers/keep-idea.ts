import { decline, saidOf } from "../../sdk/bridge.ts";
import { addIdea } from "../api/ideas.ts";
import type { Words } from "../words/index.ts";

export async function keepIdea(text: string, words: Words): Promise<void> {
  try {
    await addIdea(text, words.ideas);
  } catch (problem) {
    // An idea with no document chosen can only find its own sheet closed to more.
    const reasons = { ...words.reasons, unfit: words.takesNoMore };
    decline("unfit", { reason: saidOf(problem, reasons) ?? words.lost });
  }
}
