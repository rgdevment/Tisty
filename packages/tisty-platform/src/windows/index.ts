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
  words: { closingHide: "closingHide", noticeUrgent: "noticeUrgentWindows" },
  abilities: {
    // A Windows with the HEIF decoder draws it, which Tisty says once it knows.
    heicDrawn: false,
    pasteByKeys: false,
    nativeTyping: true,
    appleCalendar: false,
    hookExt: "ps1",
    dropInCss: false,
    clickAsksFrame: 1,
    clickFocusesButton: true,
    startupSettings: "ms-settings:startupapps",
    // WebView2 serves a scheme of the app's behind `http://<scheme>.localhost`.
    schemeOrigin: (scheme, place) =>
      place ? `http://${scheme}.${place}.addons.localhost` : `http://${scheme}.localhost`,
  },
};
