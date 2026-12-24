import { useSyncExternalStore } from "react";
import { type Kept, pluginKept } from "../api/pluginKeeping";
import { openPlugins } from "./host";
import { shutFor } from "./keeping";

export interface ShutNow {
  readonly plugin: string;
  readonly kept: Kept;
}

let shown: readonly ShutNow[] = [];
const listeners = new Set<() => void>();

function changed(next: readonly ShutNow[]) {
  shown = next;
  for (const one of listeners) one();
}

const without = (gone: (one: ShutNow) => boolean) => {
  if (shown.some(gone)) changed(shown.filter((one) => !gone(one)));
};

export const dismissShut = (plugin: string) => without((one) => one.plugin === plugin);

// Nothing when it is open again, was removed, or nothing of its own keeps it shut.
async function whyShut(plugin: string): Promise<Kept | null> {
  const kept = await pluginKept(plugin).catch(() => null);
  if (!kept || openPlugins().some((one) => one.id === plugin)) return null;
  return shutFor(kept.row, kept.paused).length > 0 ? kept : null;
}

/** Its view was in front of the person and is no longer: they are told why. One they removed says it by itself. */
export async function tellsShut(plugin: string): Promise<void> {
  const kept = await whyShut(plugin);
  if (kept) changed([...shown.filter((one) => one.plugin !== plugin), { plugin, kept }]);
}

/** What is told stays true: it follows what the person changes meanwhile, and goes once it no longer holds. */
export async function looksAgain(): Promise<void> {
  for (const { plugin } of shown) {
    const kept = await whyShut(plugin);
    if (kept) changed(shown.map((one) => (one.plugin === plugin ? { ...one, kept } : one)));
    else dismissShut(plugin);
  }
}

export function useShut(): readonly ShutNow[] {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => shown,
    () => shown,
  );
}
