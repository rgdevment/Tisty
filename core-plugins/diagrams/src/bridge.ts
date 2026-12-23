import type {
  BlockDecidedArgs,
  BlockDrawArgs,
  Drawing,
  Hello,
  Look,
  TistyMethods,
} from "tisty-api";

const BRIDGE_VERSION = 1;
const CALL_TIMEOUT_MS = 10_000;
// Tisty ends the bridge over a longer message, and counts it against the plugin.
const LARGEST_MESSAGE = 1_000_000;

const UNKNOWN = -32601;
const FAILED = -32603;

interface CopyMethods {
  "ui.copy": { args: { text: string } | { png: string }; value: null };
}

type Methods = TistyMethods & CopyMethods;
type Heard = (look: Look) => void;
type Pictured = (asked: BlockDrawArgs) => Promise<Drawing>;
type Rewritten = (source: string) => void;
type Decided = (said: BlockDecidedArgs) => void;
type Commanded = (asked: { command: string; left?: number }) => Promise<unknown>;

/** Why Tisty said no to a call, by its own code. */
export class Refused extends Error {
  readonly code: string;

  constructor(code: string) {
    super(code);
    this.code = code;
  }
}

let asked = 0;
let picturing: Pictured | null = null;
let rewriting: Rewritten | null = null;
let deciding: Decided | null = null;
let commanding: Commanded | null = null;
const waiting = new Map<number, { done: (value: unknown) => void; refuse: (why: Error) => void }>();
const lookers = new Set<Heard>();

let greeted: (hello: Hello, port: MessagePort) => void;
const met = new Promise<{ hello: Hello; port: MessagePort }>((done) => {
  greeted = (hello, port) => done({ hello, port });
});

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const isLook = (said: unknown): said is Look =>
  isRecord(said) && isRecord(said.theme) && typeof said.dark === "boolean";

const isPictureAsked = (said: unknown): said is BlockDrawArgs =>
  isRecord(said) && typeof said.source === "string" && typeof said.dark === "boolean";

const isDecided = (said: unknown): said is BlockDecidedArgs =>
  isRecord(said) && typeof said.accepted === "boolean" && typeof said.source === "string";

// What Tisty asks of a page: its new look, a picture where the page draws them, the words being written in the block's
// place, and whether it still answers.
const answer = async (method: unknown, args: unknown): Promise<unknown> => {
  if (method === "ping") return null;
  if (method === "look.changed" && isLook(args)) {
    for (const one of lookers) one(args);
    return null;
  }
  if (
    method === "block.changed" &&
    rewriting &&
    isRecord(args) &&
    typeof args.source === "string"
  ) {
    rewriting(args.source);
    return null;
  }
  if (method === "block.decided" && deciding && isDecided(args)) {
    deciding(args);
    return null;
  }
  if (method === "command.run" && commanding && isRecord(args) && typeof args.command === "string")
    return commanding(args as { command: string; left?: number });
  if (method === "block.draw" && picturing && isPictureAsked(args)) return picturing(args);
  throw new Refused("unknown");
};

const written = (message: object): string => {
  const text = JSON.stringify({ jsonrpc: "2.0", ...message });
  if (text.length > LARGEST_MESSAGE) throw new Refused("too-big");
  return text;
};

const failure = (id: number, why: unknown): string => {
  const unknown = why instanceof Refused && why.code === "unknown";
  const error = unknown
    ? { code: UNKNOWN, message: "unknown" }
    : { code: FAILED, message: "failed" };
  return written({ id, error });
};

const replied = (port: MessagePort, id: number, work: Promise<unknown>) =>
  work
    .then((result) => written({ id, result: result ?? null }))
    .catch((why: unknown) => failure(id, why))
    .then((text) => port.postMessage(text));

const read = (text: unknown): unknown => {
  try {
    return typeof text === "string" ? JSON.parse(text) : undefined;
  } catch {
    return undefined;
  }
};

function heard(event: MessageEvent) {
  const said = read(event.data);
  if (!isRecord(said) || typeof said.id !== "number") return;
  const { id } = said;
  if (typeof said.method === "string") {
    void replied(event.target as MessagePort, id, answer(said.method, said.params));
    return;
  }
  const pending = waiting.get(id);
  if (!pending) return;
  waiting.delete(id);
  if ("result" in said) pending.done(said.result);
  else pending.refuse(new Refused(isRecord(said.error) ? String(said.error.message) : "failed"));
}

// The host says hello once, on load, with the only port this frame gets: listen before anything else runs.
window.addEventListener("message", (event: MessageEvent) => {
  if (event.source !== window.top || !isRecord(event.data)) return;
  if (event.data.tisty !== BRIDGE_VERSION || event.data.kind !== "hello") return;
  const given = event.ports[0];
  if (!given || !isLook(event.data.look)) return;
  given.onmessage = heard;
  greeted(event.data as unknown as Hello, given);
});

export const hello = (): Promise<Hello> => met.then((one) => one.hello);

export function onLook(hear: Heard): () => void {
  lookers.add(hear);
  return () => lookers.delete(hear);
}

export const onChanged = (hear: Rewritten) => {
  rewriting = hear;
};

export const onDecided = (hear: Decided) => {
  deciding = hear;
};

export const onCommand = (hear: Commanded) => {
  commanding = hear;
};

export const draws = (how: Pictured) => {
  picturing = how;
};

const sent = (method: string, args: unknown, withinMs: number | null): Promise<unknown> =>
  met.then(({ port }) => {
    asked += 1;
    const id = asked;
    const text = written({ id, method, params: args });
    return new Promise((done, refuse) => {
      const timer =
        withinMs === null
          ? undefined
          : setTimeout(() => {
              waiting.delete(id);
              refuse(new Refused("timeout"));
            }, withinMs);
      waiting.set(id, {
        done: (value) => {
          clearTimeout(timer);
          done(value);
        },
        refuse: (why) => {
          clearTimeout(timer);
          refuse(why);
        },
      });
      port.postMessage(text);
    });
  });

export const call = <M extends keyof Methods>(
  method: M,
  args: Methods[M]["args"],
): Promise<Methods[M]["value"]> =>
  // A file waits on the person in Tisty's dialog, however long they take.
  sent(method, args, method === "ui.save" ? null : CALL_TIMEOUT_MS) as Promise<Methods[M]["value"]>;
