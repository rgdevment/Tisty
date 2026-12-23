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
  words: { closingHide: "closingHideBar", noticeUrgent: "noticeUrgentMac" },
  abilities: {
    // WebKit draws HEIC itself.
    heicDrawn: true,
    pasteByKeys: false,
    nativeTyping: true,
    appleCalendar: true,
    hookExt: "sh",
    dropInCss: true,
    // Asked only once, a frame held up for a moment still lost the end of half the words.
    clickAsksFrame: 2,
    clickFocusesButton: false,
    startupSettings: null,
    // WebKit serves it as the scheme itself.
    schemeOrigin: (scheme) => `${scheme}://localhost`,
  },
};
