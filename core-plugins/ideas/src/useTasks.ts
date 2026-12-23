import { useEffect, useState } from "react";
import type { MarkedIdea, TaskRead } from "tisty-api";
import { call, Refused } from "./bridge";
import { type Named, type Tasks, tasksIn } from "./marks";

// Tisty answers the same for a task that is gone and for one out of reach, unless it lacks the permission.
const gone = (why: unknown) => why instanceof Refused && why.message === "denied" && !why.lacks;

export function useTasks(marks: readonly MarkedIdea[]): Tasks {
  const [tasks, setTasks] = useState<Tasks>(new Map());
  const asked = tasksIn(marks).join(" ");
  useEffect(() => {
    if (!asked) return;
    let here = true;
    const named = asked.split(" ").map(
      (id): Promise<readonly [string, Named]> =>
        call<TaskRead>("tasks.get", { id }).then(
          ({ title }) => [id, { title }] as const,
          (why) => [id, gone(why) ? "gone" : "unread"] as const,
        ),
    );
    void Promise.all(named).then((all) => here && setTasks(new Map(all)));
    return () => {
      here = false;
    };
  }, [asked]);
  return tasks;
}
