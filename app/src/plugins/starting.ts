import type { PluginFrame } from "./frame";

// Short of what Rust takes for a window held by a plugin, so a slow one is never taken for a crash.
export const STARTS_WITHIN_MS = 5_000;
// A plugin that never talks to Tisty has nothing to say it is there: its page loaded, this long without trouble will do.
export const QUIET_FOR_MS = 1_000;
const EVERY_MS = 50;

// Resolves when the frame has started: it talked to Tisty, stayed up a while after its page loaded, or stopped.
// A frame that holds the window never lets this resolve, and that is how the next start knows.
export function started(
  frameOf: () => PluginFrame | undefined,
  withinMs = STARTS_WITHIN_MS,
  quietMs = QUIET_FOR_MS,
): Promise<void> {
  return new Promise((done) => {
    const began = Date.now();
    let loadedAt: number | undefined;
    const watch = setInterval(() => {
      const frame = frameOf();
      const now = Date.now();
      if (frame?.loaded) loadedAt ??= now;
      const up =
        frame !== undefined &&
        (frame.bridge.heard ||
          frame.bridge.stopped ||
          (loadedAt !== undefined && now - loadedAt >= quietMs));
      if (!up && now - began < withinMs) return;
      clearInterval(watch);
      done();
    }, EVERY_MS);
  });
}
