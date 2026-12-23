import en from "./words/en.json";
import es from "./words/es.json";
import fr from "./words/fr.json";

export type Word = keyof typeof en;
type Ended<K> = K extends `${infer Stem}_other` ? Stem : never;
export type Counted = Ended<Word>;

const SAID: Record<string, Partial<Record<Word, string>>> = { en, es, fr };
const FALLBACK = "en";

let code = FALLBACK;
let tongue = FALLBACK;

export function adopt(language: string) {
  code = (language || FALLBACK).replace(/_/g, "-").split(".")[0];
  const wanted = code.toLowerCase().split("-")[0];
  tongue = wanted in SAID ? wanted : FALLBACK;
  document.documentElement.lang = tongue;
}

export const locale = (): string => code;

export const t = (key: Word): string => SAID[tongue]?.[key] ?? en[key];

const holed = (text: string, holes: Readonly<Record<string, string>>): string =>
  Object.entries(holes).reduce(
    (said, [name, value]) => said.split(`{{${name}}}`).join(value),
    text,
  );

export const fill = (key: Word, name: string, other = ""): string => holed(t(key), { name, other });

export const perCount = (
  key: Counted,
  count: number,
  holes: Readonly<Record<string, string>> = {},
): string => {
  const one = new Intl.PluralRules(tongue).select(count) === "one";
  return holed(t(`${key}_${one ? "one" : "other"}` as Word), { count: String(count), ...holes });
};
