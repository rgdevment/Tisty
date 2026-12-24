/** Asks as many times as it is told, and hears only the last one: an answer that comes late never goes over a newer one. */
export function latest<Args extends readonly unknown[], T>(
  ask: (...args: Args) => Promise<T>,
  done: (value: T) => void,
  failed: (why: unknown) => void = () => undefined,
): (...args: Args) => Promise<void> {
  let last = 0;
  return async (...args) => {
    last += 1;
    const mine = last;
    try {
      const value = await ask(...args);
      if (mine === last) done(value);
    } catch (why) {
      if (mine === last) failed(why);
    }
  };
}
