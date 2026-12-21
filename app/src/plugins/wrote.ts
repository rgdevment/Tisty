import { useSyncExternalStore } from "react";
import type { OpenAsked } from "tisty-api";

export interface Wrote {
  readonly plugin: string;
  readonly tasks: readonly string[];
  readonly docs: readonly string[];
  readonly last: OpenAsked;
  readonly at: number;
}

let shown: readonly Wrote[] = [];
const listeners = new Set<() => void>();

function changed(next: readonly Wrote[]) {
  shown = next;
  for (const one of listeners) one();
}

// A plugin writing several times in a row is one notice that grows, never a stack of them.
function grown(plugin: string, last: OpenAsked, at: number) {
  const had = shown.find((one) => one.plugin === plugin);
  const joined = (ids: readonly string[] = [], id?: string) =>
    id === undefined ? ids : [...ids.filter((one) => one !== id), id];
  const tasks = joined(had?.tasks, last.task);
  const docs = joined(had?.docs, last.doc);
  changed([...shown.filter((one) => one.plugin !== plugin), { plugin, tasks, docs, last, at }]);
}

export function told(plugin: string, task: string, at = Date.now()) {
  grown(plugin, { task }, at);
}

export function toldDoc(plugin: string, doc: string, at = Date.now()) {
  grown(plugin, { doc }, at);
}

export function dismissed(plugin: string) {
  changed(shown.filter((one) => one.plugin !== plugin));
}

export function useWrote(): readonly Wrote[] {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => shown,
    () => shown,
  );
}
