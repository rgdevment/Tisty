const SEEN_WITHIN_MS = 100;

// Once what was just rendered is on screen; a page the system does not paint is not waited for.
export const painted = (): Promise<void> =>
  new Promise((done) => {
    const late = setTimeout(done, SEEN_WITHIN_MS);
    requestAnimationFrame(() =>
      setTimeout(() => {
        clearTimeout(late);
        done();
      }),
    );
  });
