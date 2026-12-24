import type { TaskCard, TistyMethods } from "tisty-api";
import { call } from "./bridge.ts";

export async function everyTask(): Promise<TaskCard[]> {
  const all: TaskCard[] = [];
  let after: string | null = null;
  do {
    const page: TistyMethods["tasks.list"]["value"] = await call(
      "tasks.list",
      after === null ? {} : { after },
    );
    all.push(...page.items);
    after = page.next;
  } while (after !== null);
  return all;
}
