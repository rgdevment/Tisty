import type {
  CaptureAnswer,
  CaptureAsked,
  DocWriteMethods,
  Hello,
  Look,
  OpenAsked,
  SheetMethods,
  SheetTold,
} from "tisty-api";

const BRIDGE_VERSION = 1;
const CALL_TIMEOUT_MS = 10_000;

interface Told {
  look: Look;
  "sheet.changed": SheetTold;
  capture: CaptureAsked;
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

const isRecord = (said: unknown): said is Record<string, unknown> =>
  typeof said === "object" && said !== null && !Array.isArray(said);

async function answer(method: unknown, args: unknown): Promise<unknown> {
  if (method === "ping") return null;
  const hear = (heard as Record<string, ((said: unknown) => unknown) | undefined>)[String(method)];
  if (!hear || typeof args !== "string") throw new Refused("unknown");
  return (await hear(JSON.parse(args))) ?? null;
}

function settle(reply: Record<string, unknown>) {
  const pending = waiting.get(reply.id as number);
  if (!pending) return;
  waiting.delete(reply.id as number);
  if (!reply.ok) return pending.refuse(new Refused(String(reply.error ?? "refused")));
  try {
    pending.done(JSON.parse(String(reply.value)));
  } catch {
    pending.refuse(new Refused("unreadable"));
  }
}

function onPort(event: MessageEvent) {
  const data: unknown = event.data;
  if (!isRecord(data)) return;
  if (data.kind === "reply") return settle(data);
  if (data.kind !== "call" || typeof data.id !== "number") return;
  const port = event.target as MessagePort;
  const { id } = data;
  answer(data.method, data.args).then(
    (value) => port.postMessage({ kind: "reply", id, ok: true, value: JSON.stringify(value) }),
    () => port.postMessage({ kind: "reply", id, ok: false }),
  );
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
  run: (said: Told[M]) => M extends "capture" ? Promise<CaptureAnswer> : unknown,
): void => {
  (heard as Record<string, unknown>)[method] = run;
};

export async function call<T>(method: string, args: unknown): Promise<T> {
  const { port } = await met;
  asked += 1;
  const id = asked;
  return new Promise<T>((done, refuse) => {
    const timer = setTimeout(() => {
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
    port.postMessage({ kind: "call", id, method, args: JSON.stringify(args) });
  });
}

type AddEntry = DocWriteMethods["docs.addEntry"];

export const addEntry = (args: AddEntry["args"]): Promise<AddEntry["value"]> =>
  call("docs.addEntry", args);

export const resize = (args: SheetMethods["sheet.resize"]["args"]): Promise<void> =>
  call<null>("sheet.resize", args).then(
    () => undefined,
    () => undefined,
  );

export const open = (args: OpenAsked): Promise<void> =>
  call<null>("ui.open", args).then(
    () => undefined,
    () => undefined,
  );
