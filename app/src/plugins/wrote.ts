import { useSyncExternalStore } from "react";

export interface Wrote {
  readonly plugin: string;
  readonly tasks: readonly string[];
  readonly at: number;
}

let shown: readonly Wrote[] = [];
const listeners = new Set<() => void>();

function changed(next: readonly Wrote[]) {
  shown = next;
  for (const one of listeners) one();
}

// A plugin writing several times in a row is one notice that grows, never a stack of them.
export function told(plugin: string, task: string, at = Date.now()) {
  const had = shown.find((one) => one.plugin === plugin);
  const tasks = had ? [...had.tasks.filter((one) => one !== task), task] : [task];
  changed([...shown.filter((one) => one.plugin !== plugin), { plugin, tasks, at }]);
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
