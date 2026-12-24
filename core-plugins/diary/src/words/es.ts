import type { Words } from "./index.ts";

const lost = "No se pudo guardar. Lo que escribiste sigue aquí";
const draftTooLong = "Es demasiado largo para quedar como borrador. Envíalo antes de salir";

export const es: Words = {
  writing: "¿Qué pasó hoy?",
  note: (most) => `Una nota corta, de ${most} caracteres como mucho`,
  stick: "Pegar nota",
  keep: "Guardar",
  lost,
  draftLost: "No se pudo guardar el borrador. Envíalo antes de salir",
  reasons: {
    "too-big": "Es demasiado largo para guardarlo. Quita algo",
    busy: "Algo más está escribiendo este documento. Inténtalo de nuevo en un momento",
    failed: lost,
    invalid: lost,
  },
  draftReasons: {
    "too-big": draftTooLong,
    full: draftTooLong,
    denied: "",
  },
};
