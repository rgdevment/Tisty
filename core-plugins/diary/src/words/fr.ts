import type { Words } from "./index.ts";

const lost = "Impossible de garder. Ce que tu as écrit est toujours ici";
const draftTooLong = "C'est trop long pour rester en brouillon. Envoie-le avant de partir";

export const fr: Words = {
  writing: "Que s'est-il passé aujourd'hui ?",
  note: (most) => `Une note courte, ${most} caractères au plus`,
  stick: "Coller une note",
  keep: "Garder",
  lost,
  draftLost: "Le brouillon n'a pas pu être gardé. Envoie-le avant de partir",
  reasons: {
    "too-big": "C'est trop long pour être gardé. Retires-en quelque chose",
    busy: "Autre chose est en train d'écrire ce document. Réessaie dans un instant",
    failed: lost,
    invalid: lost,
  },
  draftReasons: {
    "too-big": draftTooLong,
    full: draftTooLong,
    denied: "",
  },
};
