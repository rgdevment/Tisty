import { platform } from "tisty-platform";
import type { OpenPlugin } from "../api/pluginOpened";
import { openPlugins, setOpen } from "./host";

type Together = OpenPlugin & { readonly together?: boolean };

// What was asked of them while they shared a process goes unanswered for a while yet.
const ANSWERS_LATE_MS = 30_000;

const { schemeOrigin } = platform.abilities;
const HAS_PLACES = schemeOrigin("any", "place") !== schemeOrigin("any");

let partedAt: number | null = null;
// Each window counts from a number of its own: at the same one, it would open in the process another left hung.
let moves = Date.now() % 2 ** 31;
const moved = new Map<string, number>();

/** Whether Rust judged it one of Tisty's own, by who it came from and never by its name alone. */
export const isTistys = (one: Together | undefined): boolean => one?.together === true;

const shares = (one: Together) => isTistys(one) && !moved.has(one.id);

/** The place of its own where a plugin's frames load, or none for the one Tisty's own share. What shares a place shares a process, and hangs as one. */
export const ownPlace = (id: string): string | undefined => {
  const move = moved.get(id);
  if (move !== undefined) return `${move}.${id}`;
  const together = partedAt === null && openPlugins().some((one) => one.id === id && shares(one));
  return together ? undefined : id;
};

/** The process a stopped plugin leaves hung outlives its frames for some seconds, and would take in whatever loads at the same place. */
export const movesOut = (id: string): void => {
  moves += 1;
  moved.set(id, moves);
};

/** Gives each of Tisty's own a process apart from here on, with its page opened anew. */
export const parts = (): void => {
  if (partedAt !== null) return;
  partedAt = Date.now();
  setOpen(openPlugins().map((one) => (shares(one) ? { ...one } : one)));
};

/** Whether a silence says nothing of who is hung: Tisty's own share a process until the first one, and each has its own from then on. */
export const partsOnSilence = (id: string): boolean => {
  const mine = openPlugins().find((one) => one.id === id);
  if (!HAS_PLACES || !mine || !shares(mine)) return false;
  if (partedAt !== null) return Date.now() - partedAt < ANSWERS_LATE_MS;
  parts();
  return true;
};
