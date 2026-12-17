import { useSyncExternalStore } from "react";

const keyOf = (at: Date) => `${at.getFullYear()}-${at.getMonth() + 1}-${at.getDate()}`;

const told = new Set<() => void>();
let seen = "";
let waking = 0;

const look = () => {
  const now = keyOf(new Date());
  if (now !== seen) {
    seen = now;
    for (const one of told) one();
  }
  arm();
};

const arm = () => {
  window.clearTimeout(waking);
  const at = new Date();
  const next = new Date(at.getFullYear(), at.getMonth(), at.getDate() + 1);
  waking = window.setTimeout(look, next.getTime() - at.getTime() + 1000);
};

const subscribe = (change: () => void) => {
  if (!told.size) {
    seen = keyOf(new Date());
    arm();
    window.addEventListener("focus", look);
    document.addEventListener("visibilitychange", look);
  }
  told.add(change);
  return () => {
    told.delete(change);
    if (told.size) return;
    window.clearTimeout(waking);
    window.removeEventListener("focus", look);
    document.removeEventListener("visibilitychange", look);
  };
};

// Memoized drawing never reads the clock again by itself, so what says «today» reads this key.
export const useToday = (): string => useSyncExternalStore(subscribe, () => keyOf(new Date()));

export const onDayTurn = (then: () => void): (() => void) => subscribe(then);

export const noonOf = (day: string): Date => {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date, 12);
};
