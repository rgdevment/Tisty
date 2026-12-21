// What this plugin's own pages say. What Tisty says of it, such as its name and titles, is in locales/.
const WORDS = {
  en: {
    open: (tasks: number) => `Open tasks: ${tasks}`,
    refused: "Tisty did not let this view read your tasks.",
    review: (tasks: number) => `Review my open tasks (${tasks})`,
  },
  es: {
    open: (tasks: number) => `Tareas abiertas: ${tasks}`,
    refused: "Tisty no dejó que esta vista leyera tus tareas.",
    review: (tasks: number) => `Revisar mis tareas abiertas (${tasks})`,
  },
};

export const wordsOf = (language: string) => (language.startsWith("es") ? WORDS.es : WORDS.en);
