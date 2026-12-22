import { useCallback, useEffect, useRef, useState } from "react";
import type { OpenPlugin } from "tisty-api";
import { CALL_TIMEOUT_MS } from "./bridge";
import { offered } from "./host";
import { STARTS_WITHIN_MS } from "./starting";

export const IDLE_MS = 60_000;
// A page that has not talked yet still has to open: the time to start and to answer, short of what Rust waits.
export const OPENING_MS = STARTS_WITHIN_MS + CALL_TIMEOUT_MS;

export const takesCaptures = (plugin: OpenPlugin): boolean =>
  (offered(plugin).captures ?? []).length > 0;

// Which main pages the quick capture asked for: a page costs a process, so it stays only a while after its last words.
export function useOnDemand(): [ReadonlySet<string>, (plugin: string) => () => void] {
  const [wanted, setWanted] = useState<ReadonlySet<string>>(() => new Set());
  const held = useRef(new Map<string, number>());
  const leaving = useRef(new Map<string, ReturnType<typeof setTimeout>>());

  useEffect(() => {
    const timers = leaving.current;
    return () => {
      for (const one of timers.values()) clearTimeout(one);
    };
  }, []);

  const hold = useCallback((plugin: string) => {
    clearTimeout(leaving.current.get(plugin));
    held.current.set(plugin, (held.current.get(plugin) ?? 0) + 1);
    setWanted((was) => (was.has(plugin) ? was : new Set(was).add(plugin)));
    return () => {
      const left = (held.current.get(plugin) ?? 1) - 1;
      held.current.set(plugin, left);
      if (left > 0) return;
      const leave = () => setWanted((was) => new Set([...was].filter((one) => one !== plugin)));
      leaving.current.set(plugin, setTimeout(leave, IDLE_MS));
    };
  }, []);

  return [wanted, hold];
}
