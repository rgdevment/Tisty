import en from "./words/en.json";
import es from "./words/es.json";
import fr from "./words/fr.json";

export type Word = keyof typeof en;

const SAID: Record<string, Record<Word, string>> = { en, es, fr };
const FALLBACK = "en";

let code = FALLBACK;
let spoken: Record<Word, string> = en;

// The language Tisty speaks, as its look says it: the whole tag, then its language alone, then English.
export function adopt(language: string) {
  code = language || FALLBACK;
  const wanted = code.replace(/_/g, "-").split(".")[0].toLowerCase();
  const found = [wanted, wanted.split("-")[0]].find((one) => one in SAID);
  spoken = SAID[found ?? FALLBACK];
  document.documentElement.lang = found ?? FALLBACK;
}

export const locale = (): string => code;

export const t = (key: Word | string): string =>
  spoken[key as Word] ?? en[key as Word] ?? String(key);

export const hole = (name: string): string => `{{${name}}}`;

export const filled = (text: string, name: string, other?: string): string =>
  text
    .split(hole("name"))
    .join(name)
    .split(hole("other"))
    .join(other ?? "");

export const fill = (key: Word | string, name: string, other?: string): string =>
  filled(t(key), name, other);
