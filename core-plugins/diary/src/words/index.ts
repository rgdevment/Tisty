import { en } from "./en.ts";
import { es } from "./es.ts";
import { fr } from "./fr.ts";

export type Words = typeof en;

export function wordsIn(language: string): Words {
  if (language.startsWith("es")) return es;
  if (language.startsWith("fr")) return fr;
  return en;
}
