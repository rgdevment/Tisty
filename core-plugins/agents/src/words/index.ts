import { en } from "./en.ts";
import { es } from "./es.ts";
import { fr } from "./fr.ts";

/** What each language says, whole: one that leaves a phrase out does not compile. */
export type Words = typeof en;
export type Word = keyof Words;
type Ended<K> = K extends `${infer Stem}_other` ? Stem : never;
export type Counted = Ended<Word>;
type Holes = Readonly<Record<string, string>>;

export interface Speech {
  readonly locale: string;
  t(key: Word): string;
  fill(key: Word, name: string, other?: string): string;
  perCount(key: Counted, count: number, holes?: Holes): string;
}

const SAID: Readonly<Record<string, Words>> = { en, es, fr };
const FALLBACK = "en";

const holed = (text: string, holes: Holes): string =>
  Object.entries(holes).reduce(
    (said, [name, value]) => said.split(`{{${name}}}`).join(value),
    text,
  );

export function wordsIn(language: string): Speech {
  const locale = (language || FALLBACK).replace(/_/g, "-").split(".")[0];
  const wanted = locale.toLowerCase().split("-")[0];
  const tongue = wanted in SAID ? wanted : FALLBACK;
  const plurals = new Intl.PluralRules(tongue);
  const all = SAID[tongue] ?? en;
  const t = (key: Word): string => all[key];
  return {
    locale,
    t,
    fill: (key, name, other = "") => holed(t(key), { name, other }),
    perCount(key, count, holes = {}) {
      const form = plurals.select(count) === "one" ? "one" : "other";
      return holed(t(`${key}_${form}` as Word), { count: String(count), ...holes });
    },
  };
}
