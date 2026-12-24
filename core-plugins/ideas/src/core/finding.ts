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
  /** The title of the document it is a page of, or none. */
  readonly above: string;
}

/** The documents an idea may go to that say what was looked for, the last written first. */
export function docsFound(docs: readonly DocCard[], asked: string, untitled: string): Found[] {
  const named = new Map(docs.map((one) => [one.id, one.title]));
  return docs
    .filter((one) => !one.archived && !one.locked)
    .map((doc) => ({
      doc,
      title: doc.title || untitled,
      above: doc.pageOf ? (named.get(doc.pageOf) ?? "") : "",
    }))
    .filter(({ title, above }) => folded(`${title} ${above}`).includes(asked))
    .sort(
      ({ doc: one }, { doc: other }) =>
        (other.changedAt ?? "").localeCompare(one.changedAt ?? "") ||
        (one.title || "").localeCompare(other.title || ""),
    )
    .slice(0, MOST);
}
