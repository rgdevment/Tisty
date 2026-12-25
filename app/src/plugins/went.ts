import { useSyncExternalStore } from "react";
import { officialsWent } from "../api/plugins";

export type Official = "agents" | "brainsty" | "diagrams" | "diary" | "ideas";

// The officials the person turned off or removed: what was their own is not shown by Tisty in their place.
// Rust alone tells them apart from one that failed or cannot run here, which Tisty still stands in for.
let went: readonly Official[] = [];
const listeners = new Set<() => void>();

export const wentNow = (): readonly Official[] => went;

export const tellWent = (next: readonly Official[]): void => {
  if (next.join() === went.join()) return;
  went = next;
  for (const one of listeners) one();
};

// Unanswered, what was known stands.
export const askWent = (): Promise<readonly Official[]> =>
  Promise.resolve()
    .then(() => officialsWent())
    .then((said) => said ?? went)
    .catch(() => went);

let seen: Promise<void> = Promise.resolve();

export const seeWent = (): Promise<void> => {
  seen = askWent().then(tellWent);
  return seen;
};

// The plugins never wait for this answer longer than it: one that is lost must not keep them from opening.
export const WENT_WITHIN_MS = 1_000;

/** Settles once the last answer asked for is known, or is late. It asks for nothing. */
export const wentSeen = (): Promise<void> =>
  Promise.race([seen, new Promise<void>((done) => setTimeout(done, WENT_WITHIN_MS))]);

export const useAllWent = (): readonly Official[] =>
  useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    wentNow,
    wentNow,
  );

export const hasWent = (official: Official): boolean => went.includes(official);

export const useWent = (official: Official): boolean => useAllWent().includes(official);
