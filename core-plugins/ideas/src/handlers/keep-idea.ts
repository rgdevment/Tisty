import { decline, saidOf } from "../../sdk/bridge.ts";
import { addIdea } from "../api/ideas.ts";
import type { Words } from "../words/index.ts";

export async function keepIdea(text: string, words: Words): Promise<void> {
  try {
    await addIdea(text, words.ideas);
  } catch (problem) {
    decline("unfit", { reason: saidOf(problem, words.reasons) ?? words.lost });
  }
}
