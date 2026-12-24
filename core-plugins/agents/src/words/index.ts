import en from "./en.json" with { type: "json" };
import es from "./es.json" with { type: "json" };
import fr from "./fr.json" with { type: "json" };

export type Word = keyof typeof en;
type Ended<K> = K extends `${infer Stem}_other` ? Stem : never;
export type Counted = Ended<Word>;
type Holes = Readonly<Record<string, string>>;

/** What the card and the sidebar say, in one language. */
export interface Words {
  /** What the dates and the numbers are written in. */
  readonly locale: string;
  t(key: Word): string;
  fill(key: Word, name: string, other?: string): string;
  perCount(key: Counted, count: number, holes?: Holes): string;
}

const SAID: Readonly<Record<string, Readonly<Partial<Record<Word, string>>>>> = { en, es, fr };
const FALLBACK = "en";

const holed = (text: string, holes: Holes): string =>
  Object.entries(holes).reduce(
    (said, [name, value]) => said.split(`{{${name}}}`).join(value),
    text,
  );

/** The words in the language Tisty speaks, or in English when there are none in it. */
export function wordsIn(language: string): Words {
  const locale = (language || FALLBACK).replace(/_/g, "-").split(".")[0];
  const wanted = locale.toLowerCase().split("-")[0];
  const tongue = wanted in SAID ? wanted : FALLBACK;
  const plurals = new Intl.PluralRules(tongue);
  const t = (key: Word): string => SAID[tongue]?.[key] ?? en[key];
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
