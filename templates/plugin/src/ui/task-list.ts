import type { TaskCard } from "tisty-api";
import { each, made, place, say } from "../../sdk/draw.ts";
import { byOwner } from "../core/by-owner.ts";
import { dayOf, isOverdue } from "../core/overdue.ts";
import type { Words } from "../words/index.ts";

export interface TaskList {
  /** Null until they are read for the first time. */
  readonly tasks: readonly TaskCard[] | null;
  /** Why the last thing asked was not done, or null. What was read before stays. */
  readonly trouble: string | null;
}

interface Actions {
  open(id: string): void;
  retry(): void;
}

function row({ id }: TaskCard, open: Actions["open"]) {
  const title = made("button", { type: "button", className: "plain", onclick: () => open(id) });
  const due = made("time");
  const one = made("li", {}, title);
  return (task: TaskCard, words: Words) => {
    const overdue = isOverdue(task, dayOf(new Date()));
    const day = task.deadline && words.day(task.deadline);
    say(title, task.title);
    say(due, (overdue && day ? words.overdue(day) : day) ?? "");
    due.dateTime = task.deadline ?? "";
    due.className = overdue ? "trouble" : "";
    place(one, [title, day ? due : null]);
    return one;
  };
}

function group(open: Actions["open"]) {
  const title = made("h2");
  const rows = made("ul", { className: "rows" });
  const drawRows = each(
    ({ id }: TaskCard) => id,
    (task) => row(task, open),
  );
  return (said: string, tasks: readonly TaskCard[], words: Words) => {
    say(title, said);
    place(rows, drawRows(tasks, words));
    return tasks.length > 0 ? [title, rows] : [];
  };
}

/** Draws the list each time it is told it: loading, empty, read or failed. What stays keeps its element. */
export function taskList(into: Element, { open, retry }: Actions) {
  const why = made("p", { className: "trouble", role: "alert" });
  const again = made("button", { type: "button", onclick: retry });
  const failed = made("div", {}, why, again);
  const summary = made("p");
  const [forPerson, forAgents] = [group(open), group(open)];
  let drawn: TaskList | null = null;

  return (list: TaskList, words: Words): void => {
    const { tasks, trouble } = list;
    const { person, agents } = byOwner(tasks ?? []);
    const loading = tasks === null && trouble === null;
    // Written again even when it says the same, so a screen reader tells each time it failed.
    if (list !== drawn) why.replaceChildren(trouble ?? "");
    drawn = list;
    say(again, words.retry);
    say(summary, loading ? words.loading : tasks?.length ? words.count(tasks.length) : words.none);
    into.setAttribute("aria-busy", String(loading));
    place(into, [
      trouble === null ? null : failed,
      loading || tasks ? summary : null,
      ...forPerson(words.forPerson, person, words),
      ...forAgents(words.forAgents, agents, words),
    ]);
  };
}
