import type { TaskCard } from "tisty-api";

const LAST = "9999";

/** The soonest first; the ones with no deadline at the end, as Tisty gave them. */
export const byDeadline = (tasks: readonly TaskCard[]): TaskCard[] =>
  tasks.toSorted((one, other) => {
    const [mine, theirs] = [one.deadline ?? LAST, other.deadline ?? LAST];
    if (mine === theirs) return 0;
    return mine < theirs ? -1 : 1;
  });
