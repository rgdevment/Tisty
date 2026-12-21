import type { TaskCard } from "tisty-api";

/** The tasks still to do, by title. */
export function openOf(tasks: readonly TaskCard[]): TaskCard[] {
  return tasks
    .filter((task) => !task.done)
    .sort((one, other) => one.title.localeCompare(other.title));
}
