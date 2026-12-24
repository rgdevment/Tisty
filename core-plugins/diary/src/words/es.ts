import type { Words } from "./index.ts";

export const es: Words = {
  writing: "¿Qué pasó hoy?",
  note: (most) => `Una nota corta, de ${most} caracteres como mucho`,
  stick: "Pegar nota",
  keep: "Guardar",
  lost: "No se pudo guardar. Lo que escribiste sigue aquí",
  busy: "Algo más está escribiendo este documento. Inténtalo de nuevo en un momento",
  tooLong: "Es demasiado largo para guardarlo. Quita algo",
  draftTooLong: "Es demasiado largo para quedar como borrador. Envíalo antes de salir",
  draftLost: "No se pudo guardar el borrador. Envíalo antes de salir",
};
