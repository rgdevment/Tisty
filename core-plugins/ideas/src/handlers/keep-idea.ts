import { decline } from "../../sdk/bridge.ts";
import { addIdea } from "../api/ideas.ts";
import { type Words, whyNot } from "../words/index.ts";

/** Keeps what the person jotted in the quick capture, or says there why it could not. */
export async function keepIdea(text: string, words: Words): Promise<void> {
  try {
    await addIdea(text, words.ideas);
  } catch (problem) {
    decline("unfit", { reason: whyNot(words, problem) });
  }
}
