// The viewer's own words: one file per language in locales/<code>/app/viewer.json, read at build time.
import type en from "@locales/en/app/viewer.json";
import type { Say } from "tisty-sheet";

type Stripped<K> = K extends `viewer${infer Rest}` ? Uncapitalize<Rest> : never;
type Own = Stripped<keyof typeof en>;
export type Dictionary = Record<Own, string>;

const files = import.meta.glob<Record<string, string>>("@locales/*/app/viewer.json", {
  eager: true,
  import: "default",
});

const bare = (file: Record<string, string>): Record<string, string> =>
  Object.fromEntries(
    Object.entries(file).map(([key, text]) => [
      key.slice("viewer".length).replace(/^./, (one) => one.toLowerCase()),
      text,
    ]),
  );

const byCode = new Map(
  Object.entries(files).map(([path, file]) => [
    path.split("/locales/")[1].split("/")[0].toLowerCase(),
    bare(file),
  ]),
);

/** The language a request is answered in: its whole tag, then its language alone, then English. */
export const tongueOf = (asked: string | null): string => {
  const wanted = (asked ?? "en").replace(/_/g, "-").toLowerCase();
  return [wanted, wanted.split("-")[0]].find((code) => byCode.has(code)) ?? "en";
};

/** Its words, each one falling from the whole tag to the language alone and then to English. */
export const dictionaryOf = (asked: string | null): Dictionary => {
  const wanted = (asked ?? "en").replace(/_/g, "-").toLowerCase();
  const chain = [...new Set(["en", wanted.split("-")[0], wanted])];
  return Object.assign({}, ...chain.map((code) => byCode.get(code))) as Dictionary;
};

export type Words = {
  readonly locale: string;
  readonly say: (word: Own, name?: string) => string;
  readonly tell: (word: string, name?: string) => string;
  readonly sayToSheet: Say;
};

export const filled = (text: string, name = "", other = ""): string =>
  text.replaceAll("{{name}}", () => name).replaceAll("{{other}}", () => other);

export const wordsFor = (
  asked: string | null,
  dictionary: Dictionary = dictionaryOf(asked),
): Words => {
  const own = dictionary as Record<string, string>;
  return {
    locale: tongueOf(asked),
    say: (word, name) => filled(own[word], name),
    tell: (word, name) => filled(own[word] ?? word, name),
    sayToSheet: (word, ...named) => filled(own[word], named[0], named[1]),
  };
};
