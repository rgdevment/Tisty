import type { CommandAsked, Hello, Look, ReadMethods, Refusal, WriteMethods } from "tisty-api";

// What this plugin calls. Add the other groups of methods of tisty-api as you ask for their permissions.
export type Methods = ReadMethods & WriteMethods;

// Longer than Tisty's own limit, so its refusal arrives first and says why.
const LATEST_ANSWER_MS = 12_000;

export class Refused extends Error {
  readonly why: Refusal;

  constructor(why: Refusal) {
    super(why);
    this.why = why;
  }
}

type Waiting = { done: (value: unknown) => void; refuse: (why: Refused) => void };
type Heard = (args: unknown) => unknown;

const waiting = new Map<number, Waiting>();
// Tisty asks every page whether it is still there, and any answer will do.
const answers = new Map<string, Heard>([["ping", () => null]]);
let asked = 0;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

async function answer(port: MessagePort, id: number, method: string, args: unknown) {
  const heard = answers.get(method);
  if (!heard) return port.postMessage({ kind: "reply", id, ok: false });
  try {
    const value = await heard(typeof args === "string" ? JSON.parse(args) : null);
    port.postMessage({ kind: "reply", id, ok: true, value: JSON.stringify(value ?? null) });
  } catch (error) {
    console.warn(`${method} was not done`, error);
    port.postMessage({ kind: "reply", id, ok: false });
  }
}

function settle(data: Record<string, unknown>) {
  const pending = waiting.get(Number(data.id));
  if (!pending) return;
  waiting.delete(Number(data.id));
  if (data.ok === true && typeof data.value === "string") pending.done(JSON.parse(data.value));
  else pending.refuse(new Refused((data.error as Refusal | undefined) ?? "failed"));
}

function wear(look: Look) {
  for (const [token, value] of Object.entries(look.theme)) {
    document.documentElement.style.setProperty(`--${token}`, value);
  }
  document.documentElement.style.colorScheme = look.dark ? "dark" : "light";
  document.documentElement.lang = look.language;
}

// Tisty says hello once, as the page loads, with the only port it ever gives: this must listen before that.
const opened = new Promise<MessagePort>((done) => {
  window.addEventListener("message", (event: MessageEvent) => {
    const hello = event.data as Hello | undefined;
    const port = event.ports[0];
    if (event.source !== window.parent || hello?.kind !== "hello" || hello.tisty !== 1 || !port)
      return;
    port.onmessage = ({ data }: MessageEvent<unknown>) => {
      if (!isRecord(data)) return;
      if (data.kind === "reply") settle(data);
      else if (data.kind === "call")
        void answer(port, Number(data.id), String(data.method), data.args);
    };
    wear(hello.look);
    done(port);
  });
});

answers.set("look", (look) => wear(look as Look));

// Settles once Tisty is there and this page wears its colours and its language.
export const ready = opened.then(() => undefined);

export function onCommand(run: (asked: CommandAsked) => unknown) {
  answers.set("command", (args) => run(args as CommandAsked));
}

// Any call may be refused: the person may not have given its permission.
export async function call<M extends keyof Methods>(
  method: M,
  args: Methods[M]["args"],
): Promise<Methods[M]["value"]> {
  const port = await opened;
  asked += 1;
  const id = asked;
  return new Promise((done, refuse) => {
    const late = setTimeout(() => {
      waiting.delete(id);
      refuse(new Refused("timeout"));
    }, LATEST_ANSWER_MS);
    waiting.set(id, {
      done: (value) => {
        clearTimeout(late);
        done(value as Methods[M]["value"]);
      },
      refuse: (why) => {
        clearTimeout(late);
        refuse(why);
      },
    });
    port.postMessage({ kind: "call", id, method, args: JSON.stringify(args) });
  });
}
