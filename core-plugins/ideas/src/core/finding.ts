import type { DocCard } from "tisty-api";

const MOST = 12;

export const folded = (said: string): string =>
  said
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");

export interface Found {
  readonly doc: DocCard;
  readonly title: string;
  /** The title of the document it is a page of, and its language where another reads the same. None when there is neither. */
  readonly under: string;
}

function languageNamed(tag: string): string {
  try {
    const said = new Intl.DisplayNames([tag], { type: "language" }).of(tag) ?? tag;
    return said.charAt(0).toLocaleUpperCase(tag) + said.slice(1);
  } catch {
    return tag;
  }
}

/** The documents an idea may go to that say what was looked for, the last written first. */
export function docsFound(docs: readonly DocCard[], asked: string, untitled: string): Found[] {
  const byId = new Map(docs.map((one) => [one.id, one]));
  const aboveOf = (doc: DocCard) => (doc.pageOf ? byId.get(doc.pageOf) : undefined);
  // A page says no language of its own: it is in the one of the document it hangs from.
  const languageOf = (doc: DocCard) => {
    const seen = new Set([doc]);
    let root = doc;
    for (let up = aboveOf(root); up && !seen.has(up); up = aboveOf(root)) {
      seen.add(up);
      root = up;
    }
    return root.language;
  };
  const named = docs
    .filter((one) => !one.archived && !one.locked)
    .map((doc) => {
      const [title, above] = [doc.title || untitled, aboveOf(doc)?.title ?? ""];
      return { doc, title, above, said: `${title}\n${above}`, language: languageOf(doc) };
    });
  const languages = new Map<string, Set<string | null>>();
  for (const { said, language } of named) {
    languages.set(said, (languages.get(said) ?? new Set()).add(language));
  }
  return named
    .map(({ doc, title, above, said, language }) => {
      const isAlone = language === null || languages.get(said)?.size === 1;
      const under = [above, isAlone ? "" : languageNamed(language)].filter(Boolean).join(" · ");
      return { doc, title, under };
    })
    .filter(({ title, under }) => folded(`${title} ${under}`).includes(asked))
    .sort(
      ({ doc: one }, { doc: other }) =>
        (other.changedAt ?? "").localeCompare(one.changedAt ?? "") ||
        (one.title || "").localeCompare(other.title || ""),
    )
    .slice(0, MOST);
}
