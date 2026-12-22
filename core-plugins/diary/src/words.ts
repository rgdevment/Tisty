export interface Words {
  readonly writing: string;
  readonly note: string;
  readonly stick: string;
  readonly keep: string;
  readonly lost: string;
  readonly reasons: Readonly<Partial<Record<string, string>>>;
}

const SAID: Readonly<Record<"en" | "es" | "fr", Words>> = {
  en: {
    writing: "What happened today?",
    note: "A short note, {{most}} characters at most",
    stick: "Stick a note",
    keep: "Keep",
    lost: "It could not be kept. What you wrote is still here",
    reasons: {
      locked: "Today's page is locked or in the archive. Unlock it before writing in it",
      behind:
        "Your diary begins once every computer of yours runs Tisty 1.48 or later. Update the ones still on an older one",
      busy: "Something else is writing this document. Try again in a moment",
      invalid: "That is too long to keep. Take something out",
      "too-big": "That is too long to keep. Take something out",
      unfit: "Today's page has no room for more. Take something out",
      full: "Too many things at once. Try again in a moment",
      timeout: "Tisty took too long to answer. Look at today before writing it again",
    },
  },
  es: {
    writing: "¿Qué pasó hoy?",
    note: "Una nota corta, de {{most}} caracteres como mucho",
    stick: "Pegar nota",
    keep: "Guardar",
    lost: "No se pudo guardar. Lo que escribiste sigue aquí",
    reasons: {
      locked: "La página de hoy está bloqueada o archivada. Desbloquéala antes de escribir en ella",
      behind:
        "Tu diario empieza cuando todos tus equipos usen Tisty 1.48 o más nuevo. Actualiza los que sigan con uno anterior",
      busy: "Algo más está escribiendo este documento. Inténtalo de nuevo en un momento",
      invalid: "Es demasiado largo para guardarlo. Quita algo",
      "too-big": "Es demasiado largo para guardarlo. Quita algo",
      unfit: "En la página de hoy no cabe más. Quita algo",
      full: "Demasiadas cosas a la vez. Inténtalo de nuevo en un momento",
      timeout:
        "Tisty tardó demasiado en responder. Mira el día de hoy antes de escribirlo otra vez",
    },
  },
  fr: {
    writing: "Que s'est-il passé aujourd'hui ?",
    note: "Une note courte, {{most}} caractères au plus",
    stick: "Coller une note",
    keep: "Garder",
    lost: "Impossible de garder. Ce que tu as écrit est toujours ici",
    reasons: {
      locked:
        "La page du jour est verrouillée ou dans les archives. Déverrouille-la avant d'y écrire",
      behind:
        "Ton journal commence dès que chacun de tes ordinateurs utilise Tisty 1.48 ou plus récent. Mets à jour ceux qui ne le sont pas",
      busy: "Autre chose est en train d'écrire ce document. Réessaie dans un instant",
      invalid: "C'est trop long pour être gardé. Retires-en quelque chose",
      "too-big": "C'est trop long pour être gardé. Retires-en quelque chose",
      unfit: "La page du jour est pleine. Retires-en quelque chose",
      full: "Trop de choses à la fois. Réessaie dans un instant",
      timeout:
        "Tisty a mis trop de temps à répondre. Regarde la journée avant de l'écrire à nouveau",
    },
  },
};

export const wordsIn = (language: string): Words => {
  const tongue = language.slice(0, 2);
  return tongue === "es" || tongue === "fr" ? SAID[tongue] : SAID.en;
};

export const whyNot = (words: Words, problem: unknown): string =>
  (problem instanceof Error && words.reasons[problem.message]) || words.lost;
