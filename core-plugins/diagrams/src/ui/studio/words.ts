import en from "../../words/studio/en.json";
import es from "../../words/studio/es.json";
import fr from "../../words/studio/fr.json";

type Stripped<K> = K extends `diagram${infer Rest}` ? Uncapitalize<Rest> : never;
export type Word = Stripped<keyof typeof en>;
export type Dictionary = Record<Word, string>;

const bare = (file: Record<string, string>): Record<string, string> =>
  Object.fromEntries(
    Object.entries(file).map(([key, text]) => [
      key.slice("diagram".length).replace(/^./, (one) => one.toLowerCase()),
      text,
    ]),
  );

const byCode = new Map(Object.entries({ en, es, fr }).map(([code, file]) => [code, bare(file)]));

/** A language's words: its whole tag over its language alone over English, each word falling to the next. */
export const dictionaryOf = (locale: string): Dictionary => {
  const wanted = locale.replace(/_/g, "-").toLowerCase();
  const chain = [...new Set(["en", wanted.split("-")[0], wanted])];
  return Object.assign({}, ...chain.map((code) => byCode.get(code))) as Dictionary;
};

/** Says a word from the dictionary asked, with `{{name}}` filled when it carries one. */
export type Say = (word: Word, name?: string) => string;

export const sayIn =
  (words: Dictionary): Say =>
  (word, name) =>
    words[word].replace(/\{\{name\}\}/g, () => name ?? "");
