import type { TaskCard } from "tisty-api";

export function openOf(tasks: readonly TaskCard[]): TaskCard[] {
  return tasks
    .filter((task) => !task.closed)
    .sort((one, other) => one.title.localeCompare(other.title));
}
