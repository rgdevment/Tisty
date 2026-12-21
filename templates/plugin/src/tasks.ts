import type { Listed, TaskCard } from "tisty-api";
import { call } from "./bridge.ts";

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
