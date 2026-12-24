import type { TaskCard } from "tisty-api";
import { call, unminded } from "../../sdk/bridge.ts";

/** The open tasks, as many at a time as Tisty gives, so the first ones need not wait for the last. */
export async function* openTasks(): AsyncGenerator<readonly TaskCard[]> {
  let after: string | null = null;
  do {
    const { items, next }: { items: readonly TaskCard[]; next: string | null } = await call(
      "tasks.list",
      after === null ? {} : { after },
    );
    yield items;
    after = next;
  } while (after !== null);
}

/** Opens the task in Tisty, which tells the person and offers the permission when it lacks it. */
export const openTask = (id: string): void => unminded(call("ui.open", { kind: "task", id }));

export async function createTask(title: string): Promise<void> {
  await call("tasks.create", { title });
}
