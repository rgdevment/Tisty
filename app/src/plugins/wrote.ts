import { useSyncExternalStore } from "react";
import type { Thing } from "./opening";

export interface Wrote {
  readonly plugin: string;
  readonly tasks: readonly string[];
  readonly docs: readonly string[];
  readonly last: Thing;
  readonly at: number;
}

let shown: readonly Wrote[] = [];
const listeners = new Set<() => void>();

function changed(next: readonly Wrote[]) {
  shown = next;
  for (const one of listeners) one();
}

// A plugin writing several times in a row is one notice that grows, never a stack of them.
function grown(plugin: string, last: Thing, at: number) {
  const had = shown.find((one) => one.plugin === plugin);
  const joined = (kind: Thing["kind"], ids: readonly string[] = []) =>
    kind === last.kind ? [...ids.filter((one) => one !== last.id), last.id] : ids;
  const tasks = joined("task", had?.tasks);
  const docs = joined("doc", had?.docs);
  changed([...shown.filter((one) => one.plugin !== plugin), { plugin, tasks, docs, last, at }]);
}

export function told(plugin: string, task: string, at = Date.now()) {
  grown(plugin, { kind: "task", id: task }, at);
}

export function toldDoc(plugin: string, doc: string, at = Date.now()) {
  grown(plugin, { kind: "doc", id: doc }, at);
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
