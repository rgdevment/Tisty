import { letterOf, modKey } from "tisty-diagrams/macKeys";
import type { Edge, Pressed, Walk } from "tisty-platform";
import { platform } from "tisty-platform";

export { keyOf, letterOf, modKey, shortcut } from "tisty-diagrams/macKeys";
export type { Edge, LineKey } from "tisty-platform";

const keys = platform.keys;

export const { menuClick, moveKey, pastePlain: PASTE_PLAIN } = keys;
export const { moveKeys: MOVE_KEYS, moveShortcuts: MOVE_SHORTCUTS } = keys;

type Walked = Omit<Pressed, "isComposing">;

export const caretWalk = (event: Walked): Walk | null => keys.caretWalk(event, letterOf(event));

export const edgeWalk = (event: Pressed): Edge | null => {
  if (event.shiftKey || event.isComposing) return null;
  const walked = caretWalk(event);
  if (walked === "start" || walked === "end") return { toStart: walked === "start", visual: false };
  return keys.commandEdge(event);
};

export const { lineKey } = keys;

export const pageReach = (event: Pressed): "start" | "end" | null => {
  if (!event.shiftKey || event.altKey || event.isComposing || !modKey(event)) return null;
  return keys.pageEdge(event);
};

// Without Shift the same keys lay the caret at the page's edge, in one press.
export const pageJump = (event: Pressed): "start" | "end" | null => {
  if (event.shiftKey || event.altKey || event.isComposing || !modKey(event)) return null;
  return keys.pageEdge(event);
};
