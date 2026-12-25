import { en } from "./en.ts";
import { es } from "./es.ts";
import { fr } from "./fr.ts";

export type Words = typeof en;

/** The words in the language Tisty speaks, or in English when there are none in it. */
export function wordsIn(language: string): Words {
  if (language.startsWith("es")) return es;
  if (language.startsWith("fr")) return fr;
  return en;
}
