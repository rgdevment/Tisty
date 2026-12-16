import { type RefObject, useCallback, useEffect, useRef } from "react";
import { saidPlainly } from "../refusal";

interface Owning {
  tell: (problem: unknown) => void;
  onQuiet?: (said: string) => void;
  onLoss?: (said: string) => void;
  onScreen: RefObject<string | null>;
  shownFile: string | null;
}

// A notice a document raised leaves with that document; one about its save, with its next good save.
export function useOwnedNotices({ tell, onQuiet, onLoss, onScreen, shownFile }: Owning) {
  const raised = useRef(new Map<string, string>());
  const unsaved = useRef(new Map<string, string>());
  // Another document still failing with the same words keeps the notice up: hiding it would hide a real loss.
  const stillUnsaved = (said: string) => [...unsaved.current.values()].includes(said);
  const onError = useCallback(
    (problem: unknown) => {
      const said = typeof problem === "string" ? problem : saidPlainly(problem);
      if (onScreen.current) raised.current.set(said, onScreen.current);
      tell(said);
    },
    [tell, onScreen],
  );
  const onUnsaved = useCallback(
    (id: string, said: string) => {
      unsaved.current.set(id, said);
      (onLoss ?? tell)(said);
    },
    [tell, onLoss],
  );
  const onSaved = useCallback(
    (id: string) => {
      const said = unsaved.current.get(id);
      if (said === undefined) return;
      unsaved.current.delete(id);
      if (!stillUnsaved(said)) onQuiet?.(said);
    },
    [onQuiet],
  );
  useEffect(() => {
    for (const [said, file] of raised.current) {
      if (file === shownFile) continue;
      raised.current.delete(said);
      if (!stillUnsaved(said)) onQuiet?.(said);
    }
  }, [shownFile, onQuiet]);
  return { onError, onUnsaved, onSaved };
}
