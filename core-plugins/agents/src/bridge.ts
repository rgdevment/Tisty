import type { Hello, Look } from "tisty-api";
import { patienceFor } from "tisty-api/patience";

const BRIDGE_VERSION = 1;

type Heard = (said: never) => unknown;

let asked = 0;
const waiting = new Map<number, { done: (value: unknown) => void; refuse: (why: Error) => void }>();
const heard = new Map<string, Heard>();

interface Met {
  readonly hello: Hello;
  readonly port: MessagePort;
}

let greeted: (met: Met) => void;
const met = new Promise<Met>((done) => {
  greeted = done;
});

export class Refused extends Error {
  readonly said: string | null;
  readonly cause: string | null;

  constructor(code: string, said: string | null = null, cause: string | null = null) {
    super(code);
    this.said = said;
    this.cause = cause;
  }
}

const isRecord = (said: unknown): said is Record<string, unknown> =>
  typeof said === "object" && said !== null && !Array.isArray(said);

const isLook = (said: unknown): said is Look => isRecord(said) && isRecord(said.theme);

const send = (port: MessagePort, message: object) =>
  port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));

async function answer(port: MessagePort, id: number, method: string, params: unknown) {
  if (method === "ping") return send(port, { id, result: null });
  const hear = heard.get(method);
  if (!hear) return send(port, { id, error: { code: -32601, message: "unknown" } });
  try {
    send(port, { id, result: (await hear(params as never)) ?? null });
  } catch {
    send(port, { id, error: { code: -32603, message: "failed" } });
  }
}

const refusalOf = (error: unknown): Refused => {
  if (!isRecord(error)) return new Refused("failed");
  const { said, cause } = isRecord(error.data) ? error.data : {};
  const word = (one: unknown) => (typeof one === "string" ? one : null);
  return new Refused(String(error.message ?? "failed"), word(said), word(cause));
};

function settle(id: number, reply: Record<string, unknown>) {
  const pending = waiting.get(id);
  if (!pending) return;
  waiting.delete(id);
  if ("result" in reply) return pending.done(reply.result);
  pending.refuse(refusalOf(reply.error));
}

function read(text: unknown): unknown {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

function onPort(event: MessageEvent) {
  const said = read(event.data);
  if (!isRecord(said) || typeof said.id !== "number") return;
  if (typeof said.method !== "string") return settle(said.id, said);
  void answer(event.target as MessagePort, said.id, said.method, said.params);
}

window.addEventListener("message", (event: MessageEvent) => {
  if (event.source !== window.parent || !isRecord(event.data)) return;
  if (event.data.tisty !== BRIDGE_VERSION || event.data.kind !== "hello") return;
  const port = event.ports[0];
  if (!port || !isLook(event.data.look)) return;
  port.onmessage = onPort;
  greeted({ hello: event.data as unknown as Hello, port });
});

export const hello = (): Promise<Hello> => met.then((one) => one.hello);

export const hear = <T>(method: string, run: (said: T) => unknown): void => {
  heard.set(method, run as Heard);
};

const ask = async (method: string, args: unknown, within: number | null): Promise<unknown> => {
  const { port } = await met;
  asked += 1;
  const id = asked;
  return new Promise((done, refuse) => {
    const timer =
      within === null
        ? undefined
        : setTimeout(() => {
            waiting.delete(id);
            refuse(new Refused("timeout"));
          }, within);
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
    send(port, { id, method, params: args });
  });
};

export const call = <T>(method: string, args: unknown): Promise<T> =>
  ask(method, args, patienceFor(method)) as Promise<T>;

/** For what waits on the person's yes, which takes as long as they do. */
export const callForYes = <T>(method: string, args: unknown): Promise<T> =>
  ask(method, args, null) as Promise<T>;
