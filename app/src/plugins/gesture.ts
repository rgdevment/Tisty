export const GESTURE_MS = 1_000;

export interface Gesture {
  made(): void;
  spent(): boolean;
}

export function oneGesture(lasts = GESTURE_MS): Gesture {
  let at: number | undefined;
  return {
    made() {
      at = performance.now();
    },
    spent() {
      const since = at === undefined ? lasts : performance.now() - at;
      at = undefined;
      return since < lasts;
    },
  };
}
