import { useMemo, useState } from "react";
import type { DocCard } from "tisty-api";
import Dialog from "./Dialog";
import type { Words } from "./words";

const MOST = 12;

const folded = (said: string): string =>
  said
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");

interface Props {
  readonly idea: string;
  readonly docs: readonly DocCard[];
  readonly words: Words;
  readonly onDoc: (doc: DocCard) => void;
  readonly onToday: () => void;
  readonly onClose: () => void;
}

export default function FileIdea({ idea, docs, words, onDoc, onToday, onClose }: Props) {
  const [query, setQuery] = useState("");
  const asked = folded(query.trim());
  const named = useMemo(() => new Map(docs.map((one) => [one.id, one.title])), [docs]);
  const above = (doc: DocCard) => (doc.pageOf ? (named.get(doc.pageOf) ?? "") : "");
  const found = docs
    .filter((one) => !one.archived && !one.locked)
    .filter((one) => folded(`${one.title || words.untitled} ${above(one)}`).includes(asked))
    .sort(
      (one, other) =>
        (other.changedAt ?? "").localeCompare(one.changedAt ?? "") ||
        (one.title || "").localeCompare(other.title || ""),
    )
    .slice(0, MOST);
  return (
    <Dialog title={words.fileTitle} onClose={onClose}>
      <p className="idea">{idea}</p>
      <input
        autoFocus
        value={query}
        placeholder={words.find}
        aria-label={words.find}
        onChange={(event) => setQuery(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && asked && found[0]) onDoc(found[0]);
        }}
      />
      <ul className="found">
        {folded(words.today).includes(asked) && (
          <li>
            <button type="button" onClick={onToday}>
              {words.today} <small>{words.diary}</small>
            </button>
          </li>
        )}
        {found.map((one) => (
          <li key={one.id}>
            <button type="button" onClick={() => onDoc(one)}>
              {one.title || words.untitled} {above(one) && <small>{above(one)}</small>}
            </button>
          </li>
        ))}
        {found.length === 0 && <li className="none">{words.noDoc}</li>}
      </ul>
      <div className="answers">
        <button type="button" onClick={onClose}>
          {words.cancel}
        </button>
      </div>
    </Dialog>
  );
}
