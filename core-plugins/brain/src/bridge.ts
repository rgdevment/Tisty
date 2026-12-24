import type { Hello, Look, TistyMethods, UiCopyArgs, UiOpenArgs } from "tisty-api";
import { patienceFor } from "tisty-api/patience";

const BRIDGE_VERSION = 1;
const BUSY_TRIES = 30;
const BUSY_WAIT_MS = 200;

type Methods = Pick<
  TistyMethods,
  Extract<keyof TistyMethods, `links.${string}` | `store.${string}`>
>;
type Heard = (look: Look) => void;

export class Refused extends Error {
  readonly said?: string;

  constructor(why: string, said: unknown) {
    super(why);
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
function answer(method: string, look: unknown): boolean {
  if (method === "ping") return true;
  if (method !== "look.changed" || !isLook(look)) return false;
  for (const one of lookers) one(look);
  return true;
}

const send = (port: MessagePort, message: object) =>
  port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));

function read(text: unknown): unknown {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

function heard(event: MessageEvent) {
  const said = read(event.data);
  if (!isRecord(said) || typeof said.id !== "number") return;
  const { id } = said;
  if (typeof said.method === "string") {
    const port = event.target as MessagePort;
    if (answer(said.method, said.params)) return send(port, { id, result: null });
    return send(port, { id, error: { code: -32601, message: "unknown" } });
  }
  const pending = waiting.get(id);
  if (!pending) return;
  waiting.delete(id);
  if ("result" in said) return pending.done(said.result);
  const { message, data } = isRecord(said.error) ? said.error : { message: "failed" };
  pending.refuse(new Refused(String(message), isRecord(data) ? data.said : undefined));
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
    const within = patienceFor(method);
    return new Promise((done, refuse) => {
      const timer =
        within === null
          ? undefined
          : setTimeout(() => {
              waiting.delete(id);
              refuse(new Error("timeout"));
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
  });
}

const isBusy = (why: unknown): boolean => why instanceof Error && why.message === "busy";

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
export const copy = (args: UiCopyArgs): Promise<void> =>
  sent("ui.copy", args).then(() => undefined);

// Refused when Tisty said no or never answered, so the card of a file says it was not opened.
export const open = (args: UiOpenArgs): Promise<void> =>
  sent("ui.open", args).then(() => undefined);

// The window's own hands: they answer null whether or not they did anything.
export const ask = (method: "ui.open" | "ui.leave", args: object): Promise<void> =>
  sent(method, args).then(
    () => undefined,
    () => undefined,
  );
