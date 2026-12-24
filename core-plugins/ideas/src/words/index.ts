import { en, type Words } from "./en.ts";
import { es } from "./es.ts";
import { fr } from "./fr.ts";

export type { Words } from "./en.ts";

/** The words in the language Tisty speaks, or in English when there are none in it. */
export function wordsIn(language: string): Words {
  if (language.startsWith("es")) return es;
  if (language.startsWith("fr")) return fr;
  return en;
}

export const filled = (words: string, said: string | number, gap = "n"): string =>
  words.replace(`{{${gap}}}`, () => String(said));

export const whyNot = (words: Words, problem: unknown, otherwise = words.lost): string =>
  (problem instanceof Error && words.reasons[problem.message]) || otherwise;
