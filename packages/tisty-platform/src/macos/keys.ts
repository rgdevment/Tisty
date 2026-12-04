import type { Edge, Keys, Walk } from "../contract";

// Control and a letter walk the caret as every Mac text field does.
const WALKS: Readonly<Record<string, Walk>> = {
  n: "line",
  p: "line",
  f: "letter",
  b: "letter",
  a: "start",
  e: "end",
  v: "line",
};

const COMMAND_EDGES: Readonly<Record<string, Edge>> = {
  ArrowLeft: { toStart: true, visual: true },
  ArrowRight: { toStart: false, visual: true },
};

const LINE_KEYS: Readonly<Record<string, boolean>> = { Home: true, End: false };

const PAGE_EDGES: Readonly<Record<string, "start" | "end">> = {
  Home: "start",
  End: "end",
  ArrowUp: "start",
  ArrowDown: "end",
};

export const macKeys: Keys = {
  modKey: (event) => event.metaKey,
  shortcut: (key) => `⌘${key}`,
  shiftedShortcut: (key) => `⇧⌘${key}`,
  command: "⌘",
  option: "⌥",
  commandAria: "Meta",
  pastePlain: "⌥ Shift V",
  moveKeys: "⌃⌥",
  moveShortcuts: "Control+Alt+ArrowUp Control+Alt+ArrowDown",
  moveKey: (event) => event.ctrlKey && event.altKey && !event.metaKey && !event.shiftKey,
  // A Mac opens the menu on Control and a click too, as it does on the right button.
  menuClick: (event) => event.button === 2 || (event.button === 0 && event.ctrlKey),
  menuChoosesWord: true,
  deletes: (event) => event.key === "Delete" || (event.metaKey && event.key === "Backspace"),
  // A Mac gives ⌘E a meaning of its own in a field; the page keeps it from acting.
  hushedInFields: ["e"],
  caretWalk: (event, letter) =>
    event.ctrlKey && !event.metaKey && !event.altKey ? (WALKS[letter] ?? null) : null,
  commandEdge: (event) =>
    event.metaKey && !event.ctrlKey && !event.altKey ? (COMMAND_EDGES[event.key] ?? null) : null,
  lineKey: (event) => {
    const toStart = LINE_KEYS[event.key];
    if (toStart === undefined || event.isComposing) return null;
    if (event.metaKey || event.ctrlKey || event.altKey) return null;
    return { toStart, reaching: event.shiftKey };
  },
  pageEdge: (event) =>
    event.ctrlKey && event.key.startsWith("Arrow") ? null : (PAGE_EDGES[event.key] ?? null),
};
