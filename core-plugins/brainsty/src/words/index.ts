import { en } from "./en.ts";
import { es } from "./es.ts";
import { fr } from "./fr.ts";

export type Word = keyof typeof en;
export type Words = Readonly<Record<Word, string>>;

/** The words in the language Tisty speaks, or in English when there are none in it. */
export function wordsIn(language: string): Words {
  if (language.startsWith("es")) return es;
  if (language.startsWith("fr")) return fr;
  return en;
}

/** The language of the page, which Tisty says with its look. */
export const language = (): string => document.documentElement.lang || "en";

export const t = (key: Word): string => wordsIn(language())[key];

export const hole = (name: string): string => `{{${name}}}`;

export const fill = (key: Word, name: string, other = ""): string =>
  t(key)
    .replaceAll(hole("name"), () => name)
    .replaceAll(hole("other"), () => other);
