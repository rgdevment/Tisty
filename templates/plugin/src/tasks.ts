import type { Listed, TaskCard } from "tisty-api";
import { call } from "./bridge.ts";

/** Every task: Tisty gives a list some at a time, and says where the next ones begin. */
export async function everyTask(): Promise<TaskCard[]> {
  const all: TaskCard[] = [];
  let after: string | null = null;
  do {
    const page: Listed<TaskCard> = await call("tasks.list", after === null ? {} : { after });
    all.push(...page.items);
    after = page.next;
  } while (after !== null);
  return all;
}
