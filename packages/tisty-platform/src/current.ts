import type { Platform } from "./contract";
import { linux } from "./linux";
import { macos } from "./macos";
import { windows } from "./windows";

// The one place that asks which system the window runs on, once, when the module loads:
// the same bundle serves every system, and a test that fakes the browser loads it again.
const told = typeof navigator === "undefined" ? "" : navigator.userAgent;

const named = (said: string): Platform => {
  if (said.includes("Macintosh")) return macos;
  if (said.includes("Windows")) return windows;
  return linux;
};

export const current: Platform = named(told);
