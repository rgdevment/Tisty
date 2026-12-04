import type { Platform } from "../contract";
import { macKeys } from "./keys";

export const macos: Platform = {
  name: "macos",
  keys: macKeys,
  chrome: {
    buttons: "lights",
    dimsWhenAway: true,
    doubleClickGrows: true,
    rail: 76,
    scrollArrows: false,
  },
};
