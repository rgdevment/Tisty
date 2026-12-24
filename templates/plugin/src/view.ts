import type { TaskCard } from "tisty-api";
import { hello, onAsked, Refused, saidOf } from "../sdk/bridge.ts";
import { oneAtATime } from "../sdk/line.ts";
import { openTask, openTasks } from "./api/tasks.ts";
import { byDeadline } from "./core/by-deadline.ts";
import { type TaskList, taskList } from "./ui/task-list.ts";
import { wordsIn } from "./words/index.ts";

const refresh = oneAtATime(read);
let list: TaskList = { tasks: null, trouble: null };
let again: () => void = refresh;

const words = () => wordsIn(document.documentElement.lang);
const drawList = taskList(document.body, { open, retry: () => again() });
const draw = () => drawList(list, words());

async function read() {
  const tasks: TaskCard[] = [];
  const { tasks: before, trouble: mended } = list;
  // Reading mends what went wrong before it, and not a task that was not opened meanwhile.
  const showRead = () =>
    show({
      tasks: byDeadline(tasks),
      trouble: list.trouble === mended ? null : list.trouble,
    });
  try {
    for await (const some of openTasks()) {
      tasks.push(...some);
      if (before === null) showRead();
    }
    showRead();
  } catch (error) {
    tell(error, words().failed, refresh);
  }
}

async function open(id: string) {
  try {
    await openTask(id);
    if (list.trouble !== null) refresh();
  } catch (error) {
    // Tisty tells the person by itself what the plugin lacks, and offers it.
    if (error instanceof Refused && error.why === "denied") return;
    tell(error, words().notOpened, () => open(id));
  }
}

function tell(error: unknown, otherwise: string, retry: () => void) {
  again = retry;
  show({ ...list, trouble: saidOf(error) ?? otherwise });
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
