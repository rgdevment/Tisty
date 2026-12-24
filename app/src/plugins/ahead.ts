import { BridgeRefusal, type Grants, type Method, type Methods, type Refusal } from "./bridge";

// Asked again after these; any other refusal is an answer, and whoever asked gets it as it came.
const PASSING: ReadonlySet<Refusal> = new Set<Refusal>(["busy", "failed", "stopped", "timeout"]);

/** What of it the person allows, by method: the rest is not asked ahead, and the page hears why when it asks. */
export const allowedOf = <T extends { readonly method: string }>(
  asks: readonly T[],
  methods: Methods,
  grants: Grants,
  argsOf: (one: T) => unknown,
): Record<string, unknown> => {
  const may = (permission?: string) => permission !== undefined && grants.has(permission);
  return Object.fromEntries(
    asks
      .filter(({ method }) => may(methods[method]?.permission) || may(methods[method]?.beside))
      .map((one) => [one.method, argsOf(one)]),
  );
};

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
      const final =
        !halt.signal.aborted && error instanceof BridgeRefusal && !PASSING.has(error.code);
      if (signal?.aborted || final) throw error;
      return method.run(asked, signal, waiting);
    }
  };
  return { methods: { ...methods, [name]: { ...method, run } }, stop };
}

// Several at once, each let go when nobody asked for it in time: by then what it says may no longer hold. `onAllAsked`
// is told when the page has asked for the last of them.
export function allAhead(
  methods: Methods,
  asks: Readonly<Record<string, unknown>>,
  freshFor: number,
  onAllAsked: () => void = () => {},
): Ahead {
  const unasked = new Set(Object.keys(asks));
  const stops = new Map<string, () => void>();
  let all = methods;
  for (const [name, args] of Object.entries(asks)) {
    const late = setTimeout(() => one.stop(), freshFor);
    const one = askedAhead(all, name, args, () => {
      clearTimeout(late);
      if (unasked.delete(name) && unasked.size === 0) onAllAsked();
    });
    all = one.methods;
    stops.set(name, () => {
      clearTimeout(late);
      one.stop();
    });
  }
  const stop = () => {
    for (const one of stops.values()) one();
  };
  // What was read before the page wrote may no longer hold for it; what it already took is on its way.
  const written = Object.entries(all)
    .filter(([, method]) => method.lasting)
    .map(([name, method]): [string, Method] => [
      name,
      {
        ...method,
        run: (...asked) => {
          for (const one of unasked) stops.get(one)?.();
          return method.run(...asked);
        },
      },
    ]);
  return { methods: { ...all, ...Object.fromEntries(written) }, stop };
}
