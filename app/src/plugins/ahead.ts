import type { Method, Methods } from "./bridge";

export interface Ahead {
  readonly methods: Methods;
  stop(): void;
}

// Asked while the frame still loads and handed to the first call that asks for the same; any other call goes its own way.
export function askedAhead(
  methods: Methods,
  name: string,
  args: unknown,
  onAsked: () => void = () => {},
): Ahead {
  const method: Method | undefined = methods[name];
  if (!method) return { methods, stop: () => {} };
  const wanted = JSON.stringify(args);
  const halt = new AbortController();
  let ahead: Promise<unknown> | undefined = method.run(args, halt.signal);
  ahead.catch(() => undefined);
  const stop = () => {
    ahead = undefined;
    halt.abort();
  };
  const run: Method["run"] = async (asked, signal, waiting) => {
    onAsked();
    const early = ahead;
    ahead = undefined;
    if (!early) return method.run(asked, signal, waiting);
    if (signal?.aborted || JSON.stringify(asked) !== wanted) {
      halt.abort();
      return method.run(asked, signal, waiting);
    }
    signal?.addEventListener("abort", () => halt.abort(), { once: true });
    try {
      return await early;
    } catch (error) {
      if (signal?.aborted) throw error;
      return method.run(asked, signal, waiting);
    }
  };
  return { methods: { ...methods, [name]: { ...method, run } }, stop };
}
