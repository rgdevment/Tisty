import { dayIn } from "./day.ts";

export const en = {
  loading: "Reading your tasks…",
  none: "You have no open tasks.",
  count: (tasks: number) => (tasks === 1 ? "1 open task" : `${tasks} open tasks`),
  forPerson: "Waiting for you",
  forAgents: "Waiting for your agents",
  day: dayIn("en"),
  overdue: (day: string) => `Overdue · ${day}`,
  retry: "Try again",
  failed: "Your tasks could not be read.",
  notOpened: "That task could not be opened.",
  review: (tasks: number) => `Review my open tasks (${tasks})`,
};
