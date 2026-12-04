import type { Platform } from "../contract";

export const macos: Platform = {
  name: "macos",
  keys: {
    modKey: (event) => event.metaKey,
    shortcut: (key) => `⌘${key}`,
  },
};
