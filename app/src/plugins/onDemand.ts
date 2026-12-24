import { useCallback, useEffect, useRef, useState } from "react";
import type { OpenPlugin } from "../api/pluginOpened";
import { type Bridge, CALL_TIMEOUT_MS } from "./bridge";
import { kindsOf } from "./events";
import { commandsOf, offered, openPlugins } from "./host";
import { mayShare } from "./providing";
import { STARTS_WITHIN_MS } from "./starting";
import { writesOf } from "./writing";

export const IDLE_MS = 60_000;
// Short of what Rust waits, or its answer would come to nobody.
export const OPENING_MS = STARTS_WITHIN_MS + CALL_TIMEOUT_MS;

export const takesCaptures = (plugin: OpenPlugin): boolean =>
  (offered(plugin).captures ?? []).length > 0;

// One with views hears through those the person has open, and what is captured opens its page on demand.
export function inTheBack(plugin: OpenPlugin): boolean {
  if (plugin.sleeps === false) return true;
  const { commands, views, trees = [] } = offered(plugin);
  if (commands.length > 0 || trees.length > 0 || mayShare(plugin)) return true;
  return kindsOf(plugin.hears).size > 0 && views.length === 0;
}

export const sleeps = (plugin: OpenPlugin): boolean => plugin.sleeps === true && inTheBack(plugin);

/** One that sleeps but hears, or says rows of the sidebar, opens with Tisty all the same: nobody told it what it missed. */
export const opensFirst = (plugin: OpenPlugin): boolean =>
  sleeps(plugin) && (kindsOf(plugin.hears).size > 0 || (offered(plugin).trees ?? []).length > 0);

/** What the page of a plugin is made with: with anything else, it is another page. */
export const madeOf = (plugin: OpenPlugin): string =>
  JSON.stringify([
    plugin.print,
    plugin.granted,
    plugin.off ?? [],
    plugin.hears ?? [],
    plugin.sleeps ?? false,
  ]);

let waker: ((plugin: string) => void) | null = null;

export function setWaker(next: ((plugin: string) => void) | null) {
  waker = next;
}

/** Opens the page of a plugin that sleeps before it is asked for anything, or keeps it a while longer. */
export const wake = (plugin: string): void => waker?.(plugin);

export const wakeCommands = (): void => {
  for (const id of new Set(commandsOf(openPlugins()).map(({ plugin }) => plugin.id))) wake(id);
};

/** When the page of a plugin was last at work, as `performance.now()` says it: now, while something of it is pending. */
export type UsedAt = (plugin: string) => number;

const NEVER = Number.NEGATIVE_INFINITY;

/** A write in line counts as work of the page, whichever page of the plugin sent it. */
export const usedAtOf = (plugin: string, bridge: Bridge | undefined): number => {
  if (!bridge || bridge.stopped) return NEVER;
  return writesOf(plugin) ? performance.now() : bridge.usedAt;
};

export interface OnDemand {
  readonly wanted: ReadonlySet<string>;
  readonly hold: (plugin: string) => () => void;
  // Asked as a page is about to close: `wanted` may be of before someone reached for it, or it called, and then it is held.
  readonly stays: (plugin: string) => boolean;
}

// A page costs a process, so it stays only a while after its last words.
export function useOnDemand(usedAt: UsedAt = () => NEVER): OnDemand {
  const [wanted, setWanted] = useState<ReadonlySet<string>>(() => new Set());
  const held = useRef(new Map<string, number>());
  const leaving = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  const used = useRef(usedAt);
  used.current = usedAt;

  useEffect(() => {
    const timers = leaving.current;
    return () => {
      for (const one of timers.values()) clearTimeout(one);
    };
  }, []);

  const leaves = useCallback((plugin: string, after: number) => {
    const leave = () => {
      const left = used.current(plugin) + IDLE_MS - performance.now();
      if (left > 0) return leaves(plugin, left);
      leaving.current.delete(plugin);
      setWanted((was) => new Set([...was].filter((one) => one !== plugin)));
    };
    leaving.current.set(plugin, setTimeout(leave, after));
  }, []);

  const hold = useCallback(
    (plugin: string) => {
      clearTimeout(leaving.current.get(plugin));
      leaving.current.delete(plugin);
      held.current.set(plugin, (held.current.get(plugin) ?? 0) + 1);
      setWanted((was) => (was.has(plugin) ? was : new Set(was).add(plugin)));
      return () => {
        const left = (held.current.get(plugin) ?? 1) - 1;
        held.current.set(plugin, left);
        if (left === 0) leaves(plugin, IDLE_MS);
      };
    },
    [leaves],
  );

  const stays = useCallback(
    (plugin: string) => {
      if ((held.current.get(plugin) ?? 0) > 0 || leaving.current.has(plugin)) return true;
      const inUse = used.current(plugin) + IDLE_MS > performance.now();
      if (inUse) hold(plugin)();
      return inUse;
    },
    [hold],
  );

  return { wanted, hold, stays };
}
