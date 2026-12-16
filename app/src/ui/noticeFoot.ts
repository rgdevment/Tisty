import { useSyncExternalStore } from "react";

let foot: HTMLElement | null = null;
const told = new Set<() => void>();

// The open document lends the foot of its page, so a notice stands as one more line under the words.
export const lendFoot = (element: HTMLElement | null) => {
  if (foot === element) return;
  foot = element;
  for (const one of told) one();
};

const heard = (change: () => void) => {
  told.add(change);
  return () => told.delete(change);
};

export const useFoot = () => useSyncExternalStore(heard, () => foot);

export const ESCAPED = "tisty:escaped";

const heardOn = new WeakSet<Document>();

// The page keeps its own keys, so an Esc it left unused is passed up to whatever notice stands.
export const escapesFrom = (page: Document) => {
  if (heardOn.has(page)) return;
  heardOn.add(page);
  page.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    queueMicrotask(() => {
      if (!event.defaultPrevented) window.dispatchEvent(new Event(ESCAPED));
    });
  });
};
