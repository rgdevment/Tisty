import type { Platform } from "../contract";
import { ctrlKeys } from "../ctrl/keys";

export const windows: Platform = {
  name: "windows",
  keys: ctrlKeys,
  chrome: {
    buttons: "caption",
    dimsWhenAway: false,
    doubleClickGrows: false,
    rail: 56,
    // Windows keeps arrows on even the thin bar.
    scrollArrows: true,
  },
};
