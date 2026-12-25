import type { TaskCard } from "tisty-api";

let made = 0;

/** An open task with this title, and whatever else a test needs of it. */
export function task(title: string, more: Partial<TaskCard> = {}): TaskCard {
  made += 1;
  return {
    id: `task-${made}`,
    title,
    closed: false,
    closedAt: null,
    day: null,
    deadline: null,
    list: null,
    owner: "person",
    partOf: null,
    priority: null,
    tags: [],
    ...more,
  };
}
