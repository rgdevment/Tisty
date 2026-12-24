import { openLine } from "../sdk/line.ts";
import { patienceFor } from "../sdk/patience.ts";

type Said = (...args: never[]) => unknown;

/** What stands in for Tisty: `call` for what is read, `callForYes` for what waits on the person. */
export interface Stand {
  readonly hello: Said;
  readonly hear: Said;
  readonly call: Said;
  readonly callForYes: Said;
}

export class Refused extends Error {
  readonly why: string;
  readonly data: { said: string | null; cause: string | null };

  constructor(why: string, said: string | null = null, cause: string | null = null) {
    super(why);
    this.why = why;
    this.data = { said, cause };
  }
}

// A module loaded again has a class of its own, so a refusal is known by what it says.
const isBusy = (error: unknown) => (error as Partial<Refused>).why === "busy";

/** The bridge of the sdk with no Tisty behind, and its own line. */
export function bridged(stand: Stand) {
  const bridge = stand as unknown as Record<keyof Stand, (...args: unknown[]) => Promise<unknown>>;
  const inLine = openLine(isBusy);
  return {
  get hello() {
    return bridge.hello();
  },
  Refused,
  saidOf: (why: unknown) => (why instanceof Refused ? (why.data.said ?? undefined) : undefined),
  onAsked: bridge.hear,
  onCommands: (all: Record<string, (asked: object) => unknown>) =>
    bridge.hear("command.run", (asked: { command: string }) => all[asked.command]?.(asked)),
  call: (method: string, args: object) =>
    inLine(method, () =>
      method.startsWith("agents.") && patienceFor(method) === null
        ? bridge.callForYes(method, args)
        : bridge.call(method, args),
    ),
  };
}
