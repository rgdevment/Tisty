/** Does something on the page and waits for what it set off. */
export const act = async (work: () => unknown): Promise<void> => {
  await work();
  await new Promise((done) => setTimeout(done));
};

/** Speaks the language Tisty would say with its look. */
export const adopt = (language: string): void => {
  document.documentElement.lang = language;
};
