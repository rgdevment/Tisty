import { useEffect, useRef, useState } from "react";
import { type Found, type Scope, search } from "../core";
import { useDeskIfAny } from "../desk";
import { t } from "../locales";
import { saidPlainly } from "../refusal";
import Field from "./Field";

interface Props {
  fixed?: Scope;
  query?: string;
  dismissed?: boolean;
  onQuery?: (query: string) => void;
  onFound: (found: Found | null) => void;
  onError: (message: string) => void;
}

const SETTLES = 150;
const SCOPES: Scope[] = ["open", "archived", "either"];
const LABEL: Record<Scope, "scopeEither" | "scopeOpen" | "scopeArchived"> = {
  either: "scopeEither",
  open: "scopeOpen",
  archived: "scopeArchived",
};

export function useSearch(
  query: string,
  scope: Scope,
  onFound: (found: Found | null) => void,
  onError: (message: string) => void,
  dismissed = false,
) {
  const fresh = useDeskIfAny()?.carried;
  const away = useRef(dismissed);
  away.current = dismissed;
  useEffect(() => {
    if (!query.trim()) {
      onFound(null);
      return;
    }
    let mine = true;
    let asked = 0;
    let answered = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const letGo = () => answered > 0 && away.current;
    // A wider question takes longer, so its answer can land after a narrower one and leave
    // the screen saying what nobody asked any more.
    const lands = (turn: number) => {
      if (!mine || turn < answered || letGo()) return false;
      answered = turn;
      return true;
    };
    const ask = () => {
      const turn = ++asked;
      search(query, scope)
        .then((found) => lands(turn) && onFound(found))
        .catch((problem) => lands(turn) && onError(saidPlainly(problem)));
    };
    const settle = () => {
      clearTimeout(timer);
      timer = setTimeout(ask, SETTLES);
    };
    settle();
    const unheard = fresh?.heard(() => {
      if (!letGo()) settle();
    });
    return () => {
      mine = false;
      clearTimeout(timer);
      unheard?.();
    };
  }, [query, scope, onFound, onError, fresh]);
}

export default function Search({
  fixed,
  query: given,
  dismissed,
  onQuery,
  onFound,
  onError,
}: Props) {
  const [own, setOwn] = useState("");
  const query = given ?? own;
  const setQuery = onQuery ?? setOwn;
  const [attend] = useState(() => !given);
  const [scope, setScope] = useState<Scope>(fixed ?? "either");
  useSearch(query, scope, onFound, onError, dismissed);

  return (
    <div className="w-full">
      <Field
        attend={attend}
        icon="⌕"
        value={query}
        hint={t(fixed === "archived" ? "searchArchive" : "searchEverywhere")}
        onChange={setQuery}
      />

      {!fixed && (
        <div className="mt-2 flex gap-1 px-1">
          {SCOPES.map((option) => (
            <button
              type="button"
              key={option}
              onClick={() => setScope(option)}
              className={`rounded-md px-2 py-0.5 text-[11.5px] ${
                scope === option ? "bg-active text-ink" : "text-faint hover:text-soft"
              }`}
            >
              {t(LABEL[option])}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
