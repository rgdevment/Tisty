import type { CopyAsked, Hello, LinkMethods, Look, Refusal, StoreMethods } from "tisty-api";

const BRIDGE_VERSION = 1;
const CALL_TIMEOUT_MS = 10_000;
const BUSY_TRIES = 30;
const BUSY_WAIT_MS = 200;

type Methods = LinkMethods & StoreMethods;
type Reply = {
  kind: "reply";
  id: number;
  ok: boolean;
  value?: string;
  error?: Refusal;
  said?: string;
};
type Heard = (look: Look) => void;

export class Refused extends Error {
  readonly code?: Refusal;
  readonly said?: string;

  constructor({ error, said }: Pick<Reply, "error" | "said">) {
    super("refused");
    this.code = error;
    if (typeof said === "string" && said) this.said = said;
  }
}

let asked = 0;
const waiting = new Map<number, { done: (value: unknown) => void; refuse: (why: Error) => void }>();
const lookers = new Set<Heard>();

let greeted: (hello: Hello, port: MessagePort) => void;
const met = new Promise<{ hello: Hello; port: MessagePort }>((done) => {
  greeted = (hello, port) => done({ hello, port });
});

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

const isLook = (said: unknown): said is Look =>
  isRecord(said) && isRecord(said.theme) && typeof said.dark === "boolean";

// What Tisty asks of the view: its new look, and whether it still answers.
function answer(method: unknown, args: string | undefined): boolean {
  if (method === "ping") return true;
  if (method !== "look" || args === undefined) return false;
  try {
    const look: unknown = JSON.parse(args);
    if (!isLook(look)) return false;
    for (const one of lookers) one(look);
    return true;
  } catch {
    return false;
  }
}

function heard(event: MessageEvent) {
  const data: unknown = event.data;
  if (!isRecord(data)) return;
  if (data.kind === "reply") {
    const reply = data as Reply;
    const pending = waiting.get(reply.id);
    if (!pending) return;
    waiting.delete(reply.id);
    if (!reply.ok || typeof reply.value !== "string") return pending.refuse(new Refused(reply));
    try {
      pending.done(JSON.parse(reply.value));
    } catch {
      pending.refuse(new Error("unreadable"));
    }
  } else if (data.kind === "call" && typeof data.id === "number") {
    const ok = answer(data.method, typeof data.args === "string" ? data.args : undefined);
    const port = event.target as MessagePort;
    port.postMessage(
      ok ? { kind: "reply", id: data.id, ok, value: "null" } : { kind: "reply", id: data.id, ok },
    );
  }
}

// The host says hello once, on load, with the only port this frame gets: listen before anything else runs.
// The layout worker loads this module too, and it has no window to listen on.
if (typeof window !== "undefined")
  window.addEventListener("message", (event: MessageEvent) => {
    if (event.source !== window.parent || !isRecord(event.data)) return;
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

function sent(method: string, args: unknown): Promise<unknown> {
  return met.then(({ port }) => {
    asked += 1;
    const id = asked;
    return new Promise((done, refuse) => {
      const timer = setTimeout(() => {
        waiting.delete(id);
        refuse(new Error("timeout"));
      }, CALL_TIMEOUT_MS);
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
      port.postMessage({ kind: "call", id, method, args: JSON.stringify(args) });
    });
  });
}

const isBusy = (why: unknown): boolean => why instanceof Refused && why.code === "busy";

export async function call<M extends keyof Methods>(
  method: M,
  args: Methods[M]["args"],
): Promise<Methods[M]["value"]> {
  for (let left = BUSY_TRIES; ; left -= 1) {
    try {
      return (await sent(method, args)) as Methods[M]["value"];
    } catch (why) {
      if (left === 0 || !isBusy(why)) throw why;
    }
    await new Promise((done) => setTimeout(done, BUSY_WAIT_MS));
  }
}

// Refused when the clipboard took nothing, so the card never says a link was copied when it was not.
export const copy = (args: CopyAsked): Promise<void> => sent("ui.copy", args).then(() => undefined);

// The window's own hands: they answer null whether or not they did anything.
export const ask = (method: "ui.open" | "ui.leave", args: object): Promise<void> =>
  sent(method, args).then(
    () => undefined,
    () => undefined,
  );
