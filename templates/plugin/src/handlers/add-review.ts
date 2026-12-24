import { createTask, openTasks } from "../api/tasks.ts";
import type { Words } from "../words/index.ts";

export async function addReview(words: Words): Promise<void> {
  let open = 0;
  for await (const tasks of openTasks()) open += tasks.length;
  await createTask(words.review(open));
}
