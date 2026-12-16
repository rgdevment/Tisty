import { type Dispatch, type SetStateAction, useEffect, useState } from "react";
import { docs } from "./core";
import { onlyKept } from "./only";
import { stored } from "./stored";
import type { Chosen, Slice } from "./views";

type Left = { file: string | null; caret: number | null };

const lastDoc = stored<Left>("tisty.lastDoc", (said) => ({
  file: typeof said.file === "string" && said.file ? said.file : null,
  caret: typeof said.caret === "number" && said.caret >= 0 ? said.caret : null,
}));

export const docLeftOpen = (): string | null => lastDoc.current().file;

// Kept while the window is used, never on the way out: a quit from the tray gives no last word.
export const leftOn = (file: string | null) => {
  if (lastDoc.current().file === file) return;
  lastDoc.put({ file, caret: null });
};

export const caretLeft = (file: string, caret: number) => {
  const was = lastDoc.current();
  if (was.file !== file || was.caret === caret) return;
  lastDoc.put({ file, caret });
};

export const caretFor = (file: string): number | undefined => {
  const was = lastDoc.current();
  return was.file === file && was.caret !== null ? was.caret : undefined;
};

// The document left open last opens again, unless it is gone by now: then the window opens on its tasks.
export function useLeftDoc(chosen: Chosen, setChosen: Dispatch<SetStateAction<Chosen>>) {
  const [left] = useState(docLeftOpen);
  const shown = chosen.named === "docs" && chosen.doc ? chosen.doc : null;
  useEffect(() => leftOn(shown), [shown]);
  useEffect(() => {
    if (!left) return;
    let live = true;
    docs()
      .then((found) => {
        // Only a list that came back and lacks it says it is gone; no answer says nothing.
        if (!live || !found || found.docs.some((one) => one.file === left && !one.gone)) return;
        leftOn(null);
        setChosen((was) => (was.named === "docs" && was.doc === left ? tasksAtStart() : was));
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [left, setChosen]);
}

export const tasksAtStart = (): Chosen => ({
  named: "tasks",
  slice: (localStorage.getItem("tisty.slice") as Slice) ?? "today",
  lists: onlyKept(),
});

export const chosenAtStart = (): Chosen => {
  const left = docLeftOpen();
  return left ? { named: "docs", doc: left } : tasksAtStart();
};
