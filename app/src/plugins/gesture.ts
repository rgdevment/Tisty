export const GESTURE_MS = 1_000;
export const ON_ITS_WAY_MS = 100;

export interface Gesture {
  made(): void;
  spent(): Promise<boolean>;
}

export function oneGesture(lasts = GESTURE_MS): Gesture {
  let at: number | undefined;
  const waiting = new Set<() => void>();
  const taken = () => {
    const fresh = at !== undefined && performance.now() - at < lasts;
    at = undefined;
    return fresh;
  };
  return {
    made() {
      at = performance.now();
      for (const one of waiting) one();
    },
    // The gesture and the call it allows come through two ports, and nothing promises which is heard first.
    async spent() {
      if (taken()) return true;
      await new Promise<void>((done) => {
        const heard = () => {
          clearTimeout(timer);
          waiting.delete(heard);
          done();
        };
        const timer = setTimeout(heard, ON_ITS_WAY_MS);
        waiting.add(heard);
      });
      return taken();
    },
  };
}
