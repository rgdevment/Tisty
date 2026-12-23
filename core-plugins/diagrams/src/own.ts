import en from "./words/own.en.json";
import es from "./words/own.es.json";
import fr from "./words/own.fr.json";

export type Own = keyof typeof en;

const SAID: Record<string, Record<Own, string>> = { en, es, fr };
const FALLBACK = "en";

let code = FALLBACK;
let spoken: Record<Own, string> = en;

// The language Tisty speaks, as its look says it: the whole tag, then its language alone, then English.
export function adopt(language: string) {
  code = language || FALLBACK;
  const wanted = code.replace(/_/g, "-").split(".")[0].toLowerCase();
  const found = [wanted, wanted.split("-")[0]].find((one) => one in SAID) ?? FALLBACK;
  spoken = SAID[found];
  document.documentElement.lang = found;
}

export const locale = (): string => code;

export const t = (key: Own): string => spoken[key];
