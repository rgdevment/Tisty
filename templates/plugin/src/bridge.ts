import type {
  CommandAsked,
  Hello,
  Look,
  PluginMethods,
  ReadMethods,
  Refusal,
  RefusalData,
  WriteMethods,
} from "tisty-api";

export type Methods = ReadMethods & WriteMethods;

const LATEST_ANSWER_MS = 35_000;
// The person takes the time they need: given up on here, nobody would hear their yes.
// By area, since `npm run check` takes a whole name in quotes for a call of the plugin.
const ASKS_BY_AREA: Readonly<Record<string, readonly string[]>> = {
  agents: [
    "addLead",
    "copyRule",
    "createHook",
    "createRule",
    "createSkill",
    "keep",
    "moveSkill",
    "openImport",
    "runHook",
    "setHere",
    "setHook",
    "setHookEntry",
  ],
  linked: ["ask", "propose", "resolve"],
  permissions: ["ask"],
  processes: ["run"],
  ui: ["save"],
};
export const ASKS_THE_PERSON: ReadonlySet<string> = new Set(
  Object.entries(ASKS_BY_AREA).flatMap(([area, names]) => names.map((name) => `${area}.${name}`)),
);
// Tisty writes these however long it takes: given up on here, they would be sent twice.
const WRITES = /^(?:docs|tasks|store)\.(?!get|list|search)/;

export class Refused extends Error {
  readonly why: Refusal;
  readonly data?: RefusalData[keyof RefusalData] | undefined;

  constructor(why: Refusal, data?: RefusalData[keyof RefusalData]) {
    super(why);
    this.why = why;
    this.data = data;
  }
}

type Waiting = { done: (value: unknown) => void; refuse: (why: Refused) => void };
type Heard = (args: unknown) => unknown;

const MAY_SAY = { busy: 2, full: 6, "too-big": 9, unfit: 10, absent: 15 } as const;
type MaySay = keyof typeof MAY_SAY;

class No extends Error {
  readonly why: MaySay;
  readonly data: unknown;

  constructor(why: MaySay, data: unknown) {
    super(why);
    this.why = why;
    this.data = data;
  }
}

export function refuse<W extends MaySay>(
  why: W,
  data?: W extends keyof RefusalData ? RefusalData[W] : never,
): never {
  throw new No(why, data);
}

const waiting = new Map<number, Waiting>();
const answers = new Map<string, Heard>([["ping", () => null]]);
let asked = 0;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const send = (port: MessagePort, message: object) =>
  port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));

function toldFor(method: string, error: unknown) {
  if (error instanceof No) {
    const said = { code: MAY_SAY[error.why], message: error.why };
    return error.data === undefined ? said : { ...said, data: error.data };
  }
  console.warn(`${method} was not done`, error);
  return { code: -32603, message: "failed" };
}

async function answer(port: MessagePort, id: number, method: string, params: unknown) {
  const heard = answers.get(method);
  if (!heard) return send(port, { id, error: { code: -32601, message: "unknown" } });
  try {
    send(port, { id, result: (await heard(params)) ?? null });
  } catch (error) {
    send(port, { id, error: toldFor(method, error) });
  }
}

function settle(data: Record<string, unknown>) {
  const pending = waiting.get(Number(data.id));
  if (!pending) return;
  waiting.delete(Number(data.id));
  if ("result" in data) return pending.done(data.result);
  const error = data.error as { message?: Refusal; data?: RefusalData[keyof RefusalData] };
  pending.refuse(new Refused(error?.message ?? "failed", error?.data));
}

function wear(look: Look) {
  for (const [token, value] of Object.entries(look.theme)) {
    document.documentElement.style.setProperty(`--${token}`, value);
  }
  document.documentElement.style.colorScheme = look.dark ? "dark" : "light";
  document.documentElement.lang = look.language;
}

const opened = new Promise<{ port: MessagePort; hello: Hello }>((done) => {
  window.addEventListener("message", (event: MessageEvent) => {
    const hello = event.data as Hello | undefined;
    const port = event.ports[0];
    if (event.source !== window.top || hello?.kind !== "hello" || hello.tisty !== 1 || !port)
      return;
    port.onmessage = ({ data }: MessageEvent<unknown>) => {
      const said: unknown = JSON.parse(String(data));
      if (!isRecord(said)) return;
      if (typeof said.method === "string")
        void answer(port, Number(said.id), said.method, said.params);
      else settle(said);
    };
    wear(hello.look);
    done({ port, hello });
  });
});

answers.set("look.changed", (look) => wear(look as Look));

export const hello = opened.then((one) => one.hello);
export const ready = opened.then(() => undefined);

export function onAsked<M extends keyof PluginMethods>(
  method: M,
  run: (
    args: PluginMethods[M]["args"],
  ) => PluginMethods[M]["value"] | Promise<PluginMethods[M]["value"]>,
) {
  answers.set(method, (args) => run(args as PluginMethods[M]["args"]));
}

export function onCommand(run: (asked: CommandAsked) => unknown) {
  answers.set("command.run", (args) => run(args as CommandAsked));
}

export async function call<M extends keyof Methods>(
  method: M,
  args: Methods[M]["args"],
): Promise<Methods[M]["value"]> {
  const { port } = await opened;
  asked += 1;
  const id = asked;
  return new Promise((done, refuse) => {
    const late =
      ASKS_THE_PERSON.has(method) || WRITES.test(method)
        ? undefined
        : setTimeout(() => {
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
    send(port, { id, method, params: args });
  });
}
