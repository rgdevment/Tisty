import { useCallback, useEffect, useRef, useState } from "react";
import type { OpenPlugin } from "tisty-api";
import { CALL_TIMEOUT_MS } from "./bridge";
import { kindsOf } from "./events";
import { commandsOf, offered, openPlugins } from "./host";
import { mayShare } from "./providing";
import { STARTS_WITHIN_MS } from "./starting";

export const IDLE_MS = 60_000;
// Short of what Rust waits, or its answer would come to nobody.
export const OPENING_MS = STARTS_WITHIN_MS + CALL_TIMEOUT_MS;

export const takesCaptures = (plugin: OpenPlugin): boolean =>
  (offered(plugin).captures ?? []).length > 0;

// One with views hears through those the person has open, and what is captured opens its page on demand.
export function inTheBack(plugin: OpenPlugin): boolean {
  const { commands, views } = offered(plugin);
  if (commands.length > 0 || mayShare(plugin)) return true;
  return kindsOf(plugin.hears).size > 0 && views.length === 0;
}

// Only Tisty's own: another may count on what its page remembers or on a timer, and was never told it closes.
export const sleeps = (plugin: OpenPlugin): boolean =>
  plugin.provenance === "reviewedToChangeTisty" &&
  inTheBack(plugin) &&
  !mayShare(plugin) &&
  kindsOf(plugin.hears).size === 0;

let waker: ((plugin: string) => void) | null = null;

export function setWaker(next: ((plugin: string) => void) | null) {
  waker = next;
}

/** Opens the page of a plugin that sleeps before it is asked for anything, or keeps it a while longer. */
export const wake = (plugin: string): void => waker?.(plugin);

export const wakeCommands = (): void => {
  for (const id of new Set(commandsOf(openPlugins()).map(({ plugin }) => plugin.id))) wake(id);
};

// A page costs a process, so it stays only a while after its last words.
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
