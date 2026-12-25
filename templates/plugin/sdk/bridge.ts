import type {
  CommandRunArgs,
  Hello,
  Look,
  PluginMethods,
  Refusal,
  RefusalData,
  TistyCall,
  TistyMethods,
} from "tisty-api";
import { openLine } from "./line.ts";
import { wear } from "./look.ts";
import { patienceFor } from "./patience.ts";

type Data = RefusalData[keyof RefusalData];

/** What Tisty refused: decide on `why`, and show the person `saidOf`. */
export class Refused extends Error {
  readonly why: Refusal;
  readonly data: Data | undefined;

  constructor(why: Refusal, data?: Data) {
    super(why);
    this.why = why;
    this.data = data;
  }
}

/** Why it was not done, as a person reads it: in the words the plugin has for that reason, or else in Tisty's. None when neither has. */
export function saidOf(
  error: unknown,
  reasons: Readonly<Partial<Record<Refusal, string>>> = {},
): string | undefined {
  if (!(error instanceof Refused)) return undefined;
  const { why, data } = error;
  return reasons[why] ?? (data && "said" in data ? data.said : undefined);
}

const MAY_SAY = { busy: 2, full: 6, "too-big": 9, unfit: 10, absent: 15 } as const;
type MaySay = keyof typeof MAY_SAY;

class Declined extends Error {
  readonly why: MaySay;
  readonly data: unknown;

  constructor(why: MaySay, data: unknown) {
    super(why);
    this.why = why;
    this.data = data;
  }
}

/** Says no to what Tisty asks of the plugin, with a reason of its table. */
export function decline<W extends MaySay>(
  why: W,
  data?: W extends keyof RefusalData ? RefusalData[W] : never,
): never {
  throw new Declined(why, data);
}

// What a page answers with nobody listening.
const OWN: ReadonlySet<string> = new Set(["ping", "look.changed"]);
const UNKNOWN = { code: -32601, message: "unknown" };
const FAILED = { code: -32603, message: "failed" };
// Tisty closes the page of a plugin that sends a longer one.
const LONGEST_MESSAGE = 1_000_000;

interface Waiting {
  done(value: unknown): void;
  fail(why: Refused): void;
}

const waiting = new Map<number, Waiting>();
// The refusals that came from Tisty, by their code: only of those can it tell the person why.
const given = new WeakMap<Refused, number>();
const heard = new Map<string, (args: unknown) => unknown>();
const inLine = openLine((why) => why instanceof Refused && why.why === "busy");
let sent = 0;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const written = (message: object): string => {
  const text = JSON.stringify({ jsonrpc: "2.0", ...message });
  if (text.length > LONGEST_MESSAGE) throw new Refused("too-big");
  return text;
};

function read(text: unknown): unknown {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

function toldOf(method: string, error: unknown): object {
  if (error instanceof Declined) {
    const { why, data } = error;
    return { code: MAY_SAY[why], message: why, ...(data === undefined ? {} : { data }) };
  }
  const code = method === "command.run" && error instanceof Refused ? given.get(error) : undefined;
  if (code !== undefined) return { code, message: (error as Refused).why };
  console.warn(`${method} was not done`, error);
  return FAILED;
}

async function answered(method: string, params: unknown): Promise<object> {
  const hear = heard.get(method);
  if (!hear && !OWN.has(method)) return { error: UNKNOWN };
  try {
    if (method === "look.changed") wear(params as Look);
    return { result: (await hear?.(params)) ?? null };
  } catch (error) {
    return { error: toldOf(method, error) };
  }
}

async function answer(port: MessagePort, id: number, method: string, params: unknown) {
  const reply = await answered(method, params);
  try {
    port.postMessage(written({ id, ...reply }));
  } catch (error) {
    port.postMessage(written({ id, error: toldOf(method, error) }));
  }
}

function settle(id: number, reply: Record<string, unknown>) {
  const one = waiting.get(id);
  if (!one) return;
  waiting.delete(id);
  if ("result" in reply) return one.done(reply.result);
  const error = reply.error as { code?: number; message?: Refusal; data?: Data } | undefined;
  const refused = new Refused(error?.message ?? "failed", error?.data);
  if (error?.code !== undefined) given.set(refused, error.code);
  one.fail(refused);
}

const isHello = (said: unknown): said is Hello =>
  isRecord(said) && said.kind === "hello" && isRecord(said.look) && isRecord(said.look.theme);

const opened = new Promise<{ port: MessagePort; hello: Hello }>((done) => {
  window.addEventListener("message", ({ source, data, ports: [port] }: MessageEvent<unknown>) => {
    // A block hangs from the page of a document, so Tisty is the top and not always the parent.
    if (source !== window.top || !port || !isHello(data)) return;
    port.onmessage = ({ data: text }: MessageEvent<unknown>) => {
      const said = read(text);
      if (!isRecord(said) || typeof said.id !== "number") return;
      if (typeof said.method === "string") void answer(port, said.id, said.method, said.params);
      else settle(said.id, said);
    };
    wear(data.look);
    done({ port, hello: data });
  });
});

/** What Tisty says once, as the page opens; by then the page wears its colours and its language. */
export const hello: Promise<Hello> = opened.then((one) => one.hello);

// Where Tisty waits only to be heard, whatever a handler gives back will do.
type Reply<V> = [V] extends [null] ? unknown : V;

/** Answers what Tisty asks of this page. Tisty waits ten seconds for most: answer first, work after. */
export function onAsked<M extends keyof PluginMethods>(
  method: M,
  run: (
    args: PluginMethods[M]["args"],
  ) => Reply<PluginMethods[M]["value"]> | Promise<Reply<PluginMethods[M]["value"]>>,
): void {
  heard.set(method, (args) => run(args as PluginMethods[M]["args"]));
}

type CommandReply = Promise<void> | Promise<PluginMethods["command.run"]["value"]>;

/** One handler for each command of the manifest, by its id. */
export function onCommands(
  handlers: Readonly<Record<string, (asked: CommandRunArgs) => CommandReply>>,
): void {
  const all = new Map(Object.entries(handlers));
  onAsked("command.run", async (asked) => {
    const run = all.get(asked.command);
    if (!run) throw new Error(`no handler for the command ${asked.command}`);
    return (await run(asked)) || null;
  });
}

async function send(method: string, args: object): Promise<unknown> {
  const { port } = await opened;
  sent += 1;
  const id = sent;
  const text = written({ id, method, params: args });
  const patience = patienceFor(method);
  return new Promise((done, fail) => {
    const late =
      patience === null
        ? undefined
        : setTimeout(() => settle(id, { error: { message: "timeout" } }), patience);
    waiting.set(id, {
      done: (value) => {
        clearTimeout(late);
        done(value);
      },
      fail: (why) => {
        clearTimeout(late);
        fail(why);
      },
    });
    port.postMessage(text);
  });
}

/** Asks Tisty for something. Any call may be refused, and then it throws a `Refused`. */
export const call: TistyCall = <M extends keyof TistyMethods>(
  method: M,
  args: TistyMethods[M]["args"],
) => inLine(method, () => send(method, args)) as Promise<TistyMethods[M]["value"]>;

/** Lets a refusal go, and leaves it in the console: for what Tisty tells the person itself, or what loses nothing. Never for what holds their work. */
export const unminded = (asked: Promise<unknown>): void =>
  void asked.catch((why: unknown) => console.warn("Tisty did not do it", why));
