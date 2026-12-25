import { dayIn } from "./day.ts";
import type { Words } from "./index.ts";

export const fr: Words = {
  loading: "Lecture de tes tâches…",
  none: "Tu n'as aucune tâche ouverte.",
  count: (tasks) => (tasks > 1 ? `${tasks} tâches ouvertes` : `${tasks} tâche ouverte`),
  forPerson: "En attente pour toi",
  forAgents: "En attente pour tes agents",
  day: dayIn("fr"),
  overdue: (day) => `Échéance dépassée · ${day}`,
  retry: "Réessayer",
  failed: "Tes tâches n'ont pas pu être lues.",
  notOpened: "Cette tâche n'a pas pu être ouverte.",
  review: (tasks) => `Revoir mes tâches ouvertes (${tasks})`,
};
