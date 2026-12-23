import { useEffect, useState } from "react";
import type { MarkedIdea, TaskRead } from "tisty-api";
import { call, Refused } from "./bridge";
import { type Named, type Tasks, tasksIn } from "./marks";

const named = (id: string): Promise<Named> =>
  call<TaskRead>("tasks.get", { id }).then(
    ({ title }) => ({ title }),
    (why) => (why instanceof Refused && why.message === "missing" ? "gone" : "unread"),
  );

// One after another, since Tisty refuses a page that asks too much at once; and none without the permission, since asking would offer it again.
export function useTasks(marks: readonly MarkedIdea[], may: boolean): Tasks | null {
  const [tasks, setTasks] = useState<Tasks>(new Map());
  const asked = may ? tasksIn(marks).join(" ") : "";
  useEffect(() => {
    if (!asked) return;
    let here = true;
    const ask = async () => {
      for (const id of asked.split(" ")) {
        const said = await named(id);
        if (!here) return;
        setTasks((were) => new Map(were).set(id, said));
      }
    };
    void ask();
    return () => {
      here = false;
    };
  }, [asked]);
  return may ? tasks : null;
}
