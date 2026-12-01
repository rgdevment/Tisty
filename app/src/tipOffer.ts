import { useCallback, useEffect, useRef, useState } from "react";
import { keepSettings, settings, shortcut } from "./core";
import { tipDone, tipDue } from "./tipCalls";
import { type Shown, shown as shownOf } from "./tipping";

export const QUIET = "tips";
const SETTLE_MS = 2000;
const AGAIN_MS = 60 * 60 * 1000;

export const writing = (at: Element | null = document.activeElement): boolean =>
  at instanceof HTMLElement &&
  (at.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(at.tagName));

export function useTipOffer(ready: boolean, looked: unknown) {
  const [tip, setTip] = useState<Shown | null>(null);
  const [back, setBack] = useState(0);
  const shown = useRef(false);
  const askedAt = useRef<number | null>(null);

  useEffect(() => {
    const came = () => setBack((was) => was + 1);
    window.addEventListener("focus", came);
    return () => window.removeEventListener("focus", came);
  }, []);

  useEffect(() => {
    const soon = () => askedAt.current !== null && Date.now() - askedAt.current < AGAIN_MS;
    if (!ready || shown.current || soon()) return;
    const timer = window.setTimeout(() => {
      if (shown.current || soon() || writing() || document.visibilityState !== "visible") return;
      askedAt.current = Date.now();
      tipDue()
        .then(async (due) => {
          if (!due) return;
          const keys = due.id === "quick-capture" ? await shortcut("task").catch(() => null) : null;
          const made = shownOf(due, keys);
          if (!made) return;
          shown.current = true;
          setTip(made);
        })
        .catch(() => {});
    }, SETTLE_MS);
    return () => window.clearTimeout(timer);
  }, [ready, looked, back]);

  const settle = useCallback(
    (forever: boolean) => {
      if (!tip) return Promise.resolve();
      shown.current = false;
      setTip(null);
      return tipDone(tip.id, forever);
    },
    [tip],
  );

  const silence = useCallback(() => {
    setTip(null);
    return settings().then((kept) =>
      kept.quiet.includes(QUIET) ? kept : keepSettings({ ...kept, quiet: [...kept.quiet, QUIET] }),
    );
  }, []);

  return { tip, settle, silence };
}
