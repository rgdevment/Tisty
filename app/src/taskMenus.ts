import { asTaskLink } from "./copying";
import type { Task } from "./core";
import { t } from "./locales";
import type { Choice } from "./ui/Menu";

export interface TaskHands {
  noted: (text: string) => void;
  fail: (problem: unknown) => void;
}

/** Copies the task's link and says so, as a document's own Copy link does. */
export const copyTaskLink = (task: Pick<Task, "id" | "title">, h: TaskHands): Promise<void> =>
  asTaskLink(task.id, task.title).then(() => h.noted(t("linkCopied")), h.fail);

export const taskLinkChoice = (onPick: () => void): Choice => ({
  key: "copyLink",
  icon: "↗",
  label: t("copyLink"),
  onPick,
});

/** What a task row offers on its own menu. */
export const taskChoices = (task: Pick<Task, "id" | "title">, h: TaskHands): Choice[] => [
  taskLinkChoice(() => void copyTaskLink(task, h)),
];
