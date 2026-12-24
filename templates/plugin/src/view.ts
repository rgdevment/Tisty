import type { TaskCard } from "tisty-api";
import { hello, onAsked, saidOf } from "../sdk/bridge.ts";
import { oneAtATime } from "../sdk/line.ts";
import { openTask, openTasks } from "./api/tasks.ts";
import { byDeadline } from "./core/by-deadline.ts";
import { type TaskList, taskList } from "./ui/task-list.ts";
import { wordsIn } from "./words/index.ts";

const refresh = oneAtATime(read);
let list: TaskList = { tasks: null, trouble: null };

const words = () => wordsIn(document.documentElement.lang);
const drawList = taskList(document.body, { open, retry: refresh });
const draw = () => drawList(list, words());

async function read() {
  const tasks: TaskCard[] = [];
  const first = list.tasks === null;
  try {
    for await (const some of openTasks()) {
      tasks.push(...some);
      if (first) show({ tasks: byDeadline(tasks), trouble: null });
    }
    show({ tasks: byDeadline(tasks), trouble: null });
  } catch (error) {
    show({ ...list, trouble: saidOf(error) ?? words().failed });
  }
}

// When it lacks the permission, Tisty itself tells the person and offers it.
function open(id: string) {
  openTask(id).catch((why) => console.warn("the task was not opened", why));
}

function show(next: TaskList) {
  list = next;
  draw();
}

onAsked("events.changed", refresh);
onAsked("look.changed", draw);
// Without the permission to hear of changes, this is when the list catches up.
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") refresh();
});
await hello;
draw();
refresh();
