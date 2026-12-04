import type { Keys } from "../contract";

// Not a system: the keys of every system where Ctrl commands, lent to windows/ and linux/.
// ⌘ counts too, so a Mac keyboard plugged in still commands.
export const ctrlKeys: Keys = {
  modKey: (event) => event.ctrlKey || event.metaKey,
  shortcut: (key) => `Ctrl+${key}`,
};
