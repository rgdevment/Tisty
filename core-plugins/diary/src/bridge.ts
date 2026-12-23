import type {
  CaptureKeepArgs,
  Hello,
  Look,
  SheetChangedArgs,
  TistyMethods,
  UiOpenArgs,
} from "tisty-api";

const BRIDGE_VERSION = 1;
const CALL_TIMEOUT_MS = 10_000;
// Tisty writes however long it takes, so a write waits for its answer: given up on here, the person would send it twice.
const WRITES: readonly string[] = ["docs.addEntry"];
// Tisty closes a page whose message passes this, with everything written in it.
const LARGEST_MESSAGE = 1_000_000;

interface Told {
  "look.changed": Look;
  "sheet.changed": SheetChangedArgs;
  "capture.keep": CaptureKeepArgs;
}
type Heard = { [M in keyof Told]?: (said: Told[M]) => unknown };

let asked = 0;
const waiting = new Map<number, { done: (value: unknown) => void; refuse: (why: Error) => void }>();
const heard: Heard = {};

let greeted: (met: { hello: Hello; port: MessagePort }) => void;
const met = new Promise<{ hello: Hello; port: MessagePort }>((done) => {
  greeted = done;
});

export class Refused extends Error {}

// What was captured was not kept, said in the person's language.
export class Unkept extends Error {}

const UNFIT = 10;

const refusalOf = (why: unknown) =>
  why instanceof Unkept
    ? { code: UNFIT, message: "unfit", data: { reason: why.message } }
    : { code: -32603, message: "failed" };

const isRecord = (said: unknown): said is Record<string, unknown> =>
  typeof said === "object" && said !== null && !Array.isArray(said);

const worded = (message: object): string => JSON.stringify({ jsonrpc: "2.0", ...message });

const send = (port: MessagePort, message: object) => port.postMessage(worded(message));

async function answer(port: MessagePort, id: number, method: string, params: unknown) {
  if (method === "ping") return send(port, { id, result: null });
  const hear = (heard as Record<string, ((said: unknown) => unknown) | undefined>)[method];
  if (!hear) return send(port, { id, error: { code: -32601, message: "unknown" } });
  try {
    send(port, { id, result: (await hear(params)) ?? null });
  } catch (why) {
    send(port, { id, error: refusalOf(why) });
  }
}

function settle(id: number, reply: Record<string, unknown>) {
  const pending = waiting.get(id);
  if (!pending) return;
  waiting.delete(id);
  if ("result" in reply) return pending.done(reply.result);
  const why = isRecord(reply.error) ? reply.error.message : undefined;
  pending.refuse(new Refused(String(why ?? "failed")));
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
  if (!port) return;
  port.onmessage = onPort;
  greeted({ hello: event.data as unknown as Hello, port });
});

export const hello = (): Promise<Hello> => met.then((one) => one.hello);

export const hear = <M extends keyof Told>(
  method: M,
  run: (said: Told[M]) => M extends "capture.keep" ? Promise<null> : unknown,
): void => {
  (heard as Record<string, unknown>)[method] = run;
};

export async function call<T>(method: string, args: unknown): Promise<T> {
  const { port } = await met;
  asked += 1;
  const id = asked;
  const text = worded({ id, method, params: args });
  if (text.length > LARGEST_MESSAGE) throw new Refused("too-big");
  return new Promise<T>((done, refuse) => {
    const timer = WRITES.includes(method)
      ? undefined
      : setTimeout(() => {
          waiting.delete(id);
          refuse(new Refused("timeout"));
        }, CALL_TIMEOUT_MS);
    const ended =
      <V>(then: (value: V) => void) =>
      (value: V) => {
        clearTimeout(timer);
        then(value);
      };
    waiting.set(id, { done: ended(done as (value: unknown) => void), refuse: ended(refuse) });
    port.postMessage(text);
  });
}

type AddEntry = TistyMethods["docs.addEntry"];

export const addEntry = (args: AddEntry["args"]): Promise<AddEntry["value"]> =>
  call("docs.addEntry", args);

export const resize = (args: TistyMethods["sheet.resize"]["args"]): Promise<void> =>
  call<null>("sheet.resize", args).then(
    () => undefined,
    () => undefined,
  );

export const open = (args: UiOpenArgs): Promise<void> =>
  call<null>("ui.open", args).then(
    () => undefined,
    () => undefined,
  );
