import type { Words } from "./index.ts";

export const fr: Words = {
  writing: "Que s'est-il passé aujourd'hui ?",
  note: (most) => `Une note courte, ${most} caractères au plus`,
  stick: "Coller une note",
  keep: "Garder",
  lost: "Impossible de garder. Ce que tu as écrit est toujours ici",
  busy: "Autre chose est en train d'écrire ce document. Réessaie dans un instant",
  tooLong: "C'est trop long pour être gardé. Retires-en quelque chose",
  draftTooLong: "C'est trop long pour rester en brouillon. Envoie-le avant de partir",
  draftLost: "Le brouillon n'a pas pu être gardé. Envoie-le avant de partir",
};
