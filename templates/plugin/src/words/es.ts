import { dayIn } from "./day.ts";
import type { Words } from "./index.ts";

export const es: Words = {
  loading: "Leyendo tus tareas…",
  none: "No tienes tareas abiertas.",
  count: (tasks) => (tasks === 1 ? "1 tarea abierta" : `${tasks} tareas abiertas`),
  forPerson: "Pendientes para ti",
  forAgents: "Pendientes para tus agentes",
  day: dayIn("es"),
  overdue: (day) => `Vencida · ${day}`,
  retry: "Reintentar",
  failed: "No se pudieron leer tus tareas.",
  notOpened: "No se pudo abrir esa tarea.",
  review: (tasks) => `Revisar mis tareas abiertas (${tasks})`,
};
