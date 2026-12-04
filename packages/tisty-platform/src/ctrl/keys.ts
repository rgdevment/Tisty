import type { Keys } from "../contract";

const PAGE_EDGES: Readonly<Record<string, "start" | "end">> = { Home: "start", End: "end" };

// Not a system: the keys of every system where Ctrl commands, lent to windows/ and linux/.
// ⌘ counts too, so a Mac keyboard plugged in still commands.
export const ctrlKeys: Keys = {
  modKey: (event) => event.ctrlKey || event.metaKey,
  shortcut: (key) => `Ctrl+${key}`,
  shiftedShortcut: (key) => `Ctrl+Shift+${key}`,
  command: "Ctrl",
  option: "Alt",
  commandAria: "Control",
  pastePlain: "Shift V",
  moveKeys: "Alt",
  moveShortcuts: "Alt+ArrowUp Alt+ArrowDown",
  moveKey: (event) => event.altKey,
  menuClick: (event) => event.button === 2,
  menuChoosesWord: false,
  deletes: (event) => event.key === "Delete",
  hushedInFields: [],
  caretWalk: () => null,
  commandEdge: () => null,
  lineKey: () => null,
  pageEdge: (event) => PAGE_EDGES[event.key] ?? null,
};
