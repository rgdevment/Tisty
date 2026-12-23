import type { Platform } from "../contract";
import { ctrlKeys } from "../ctrl/keys";

// Today's "neither Mac nor Windows": what vitest's window gets, and every other system with it.
export const linux: Platform = {
  name: "linux",
  keys: ctrlKeys,
  chrome: {
    buttons: "caption",
    dimsWhenAway: false,
    doubleClickGrows: false,
    rail: 56,
    scrollArrows: false,
  },
  // Today's words and abilities for "neither Mac nor Windows", kept as they were until linux/ gets its own.
  words: { closingHide: "closingHide", noticeUrgent: "noticeUrgentWindows" },
  abilities: {
    heicDrawn: false,
    pasteByKeys: true,
    nativeTyping: false,
    appleCalendar: false,
    hookExt: "sh",
    dropInCss: false,
    clickAsksFrame: 1,
    clickFocusesButton: true,
    startupSettings: "ms-settings:startupapps",
    schemeOrigin: (scheme) => `http://${scheme}.localhost`,
  },
};
