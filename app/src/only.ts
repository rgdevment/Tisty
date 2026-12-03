import { type Dispatch, type SetStateAction, useEffect, useMemo } from "react";
import type { List, Whole } from "./core";
import { useGrouped } from "./grouping";
import type { Chosen } from "./views";

export const keepOnly = (lists: string[]) => {
  try {
    window.localStorage.setItem("tisty.only", JSON.stringify(lists));
  } catch {}
};

export const onlyKept = (): string[] => {
  try {
    const said: unknown = JSON.parse(window.localStorage.getItem("tisty.only") ?? "[]");
    return Array.isArray(said) ? said.filter((one) => typeof one === "string") : [];
  } catch {
    return [];
  }
};

export const useOnly = (chosen: Chosen): [Chosen, boolean] => {
  const byList = useGrouped() === "list";
  const seen = useMemo(
    () => (byList && chosen.lists?.length ? { ...chosen, lists: undefined } : chosen),
    [chosen, byList],
  );
  return [seen, byList];
};

export const useOnlyAlive = (
  known: List[] | undefined,
  chosen: Chosen,
  setChosen: Dispatch<SetStateAction<Chosen>>,
) => {
  useEffect(() => {
    const wanted = chosen.lists;
    if (!known || !wanted?.length) return;
    const alive = wanted.filter((id) => known.some((one) => one.id === id));
    if (alive.length === wanted.length) return;
    keepOnly(alive);
    setChosen((was) => ({ ...was, lists: alive }));
  }, [known, chosen.lists, setChosen]);
};

// A project goes from the filter once its whole is gone or holds no parts any more. Only a fresh
// snapshot judges it: a project just chosen may be newer than the snapshot on screen.
export const useWholesAlive = (
  known: Record<string, Whole> | undefined,
  setChosen: Dispatch<SetStateAction<Chosen>>,
) => {
  useEffect(() => {
    if (!known) return;
    setChosen((was) => {
      const wanted = was.wholes;
      if (!wanted?.length) return was;
      const alive = wanted.filter((id) => id in known);
      if (alive.length === wanted.length) return was;
      return { ...was, wholes: alive.length > 0 ? alive : undefined };
    });
  }, [known, setChosen]);
};
