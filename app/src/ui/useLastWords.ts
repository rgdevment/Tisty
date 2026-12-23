import { useCallback, useEffect, useState } from "react";
import { PATIENCE } from "../saving";

export const SAID_AFTER = 1_000;

type Waited = "saving" | "asks" | null;

/** What to tell of a document that waits for its last words to be written, and how to go on waiting. */
export function useLastWords(
  file: string | undefined,
  waitsFor: (file: string) => Promise<unknown> | undefined,
): [Waited, () => void] {
  const [waited, setWaited] = useState<Waited>(null);
  const [round, setRound] = useState(0);

  useEffect(() => {
    const work = file && waitsFor(file);
    if (!work) return setWaited(null);
    let mine = true;
    const say = (what: Waited) => () => {
      if (mine) setWaited(what);
    };
    const soon = setTimeout(say("saving"), SAID_AFTER);
    const late = setTimeout(say("asks"), PATIENCE);
    const over = () => {
      clearTimeout(soon);
      clearTimeout(late);
    };
    work.then(say(null), say(null)).finally(over);
    return () => {
      mine = false;
      over();
    };
  }, [file, waitsFor, round]);

  const again = useCallback(() => {
    setWaited("saving");
    setRound((many) => many + 1);
  }, []);
  return [waited, again];
}
