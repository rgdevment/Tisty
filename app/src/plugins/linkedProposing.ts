import type { LinkedAnswer, OpenPlugin } from "tisty-api";
import { pluginAgentsYes, pluginLinkedYes } from "../api/plugins";
import { askPerson, LeftOut, oneAtATime, type WriteAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import { called } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes, turnedDown } from "./noes";

export const PROPOSE_METHOD = "linked.propose";
export const RESOLVE_METHOD = "linked.resolve";
export const KEEP_METHOD = "agents.keep";

type Ask = { kind: "ask"; ticket: string; print: string } & Omit<WriteAsked, "kind" | "plugin">;
type Looked = { kind: "settled" } | Ask;
type Among = { path: string } & (Looked | { kind: "refused"; why: string });
type Together = { kind: "together"; files: readonly Among[] };

type Said = readonly { path: string; answer: LinkedAnswer }[];

const WHY: readonly LinkedAnswer[] = ["unfit", "too-big", "missing", "barred", "denied"];
const whyOf = (code: string): LinkedAnswer => WHY.find((one) => one === code) ?? "failed";
const triedAs = (problem: unknown): LinkedAnswer =>
  (problem as { code?: unknown } | undefined)?.code === "changed" ? "changed" : "failed";

function endedAll(args: unknown, answer: LinkedAnswer): Said {
  const changes = (args as { changes?: unknown } | null)?.changes;
  if (!Array.isArray(changes)) throw new BridgeRefusal("invalid");
  return changes.flatMap((one: { path?: unknown } | null) =>
    typeof one?.path === "string" ? [{ path: one.path, answer }] : [],
  );
}

// Rust hands the change to the window alone: the plugin learns how it ended, never what the file held.
async function changed(
  plugin: OpenPlugin,
  allowed: () => boolean,
  method: string,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
  write: typeof pluginLinkedYes = pluginLinkedYes,
  ended: (answer: LinkedAnswer) => Said = (answer) => endedAll(args, answer),
): Promise<Said> {
  if (!allowed()) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return ended("declined");
  const looked = (await called(plugin.id, method, args, signal)) as Looked | Together;
  if (looked.kind === "settled") return ended("done");
  if (looked.kind === "together") return several(plugin, allowed, looked.files, signal, waiting);
  const { ticket, print, ...shown } = looked;
  // A command may have ended while Rust looked.
  if (!allowed()) throw new BridgeRefusal("denied");
  if (saidNoTo(plugin.id, print)) return ended("declined");
  let failed = false;
  const yes = await waiting(
    askPerson(
      { ...shown, kind: "write", plugin: plugin.name },
      () =>
        write(plugin.id, ticket).catch((problem) => {
          failed = true;
          throw problem;
        }),
      signal,
    ),
  );
  if (yes) saidYes(plugin.id);
  else if (!signal?.aborted) saidNo(plugin.id, print, failed);
  return ended(yes === null ? "declined" : "done");
}

async function several(
  plugin: OpenPlugin,
  allowed: () => boolean,
  files: readonly Among[],
  signal: AbortSignal | undefined,
  waiting: Waiting,
): Promise<Said> {
  if (!allowed()) throw new BridgeRefusal("denied");
  const asks = files.filter(
    (one): one is { path: string } & Ask => one.kind === "ask" && !saidNoTo(plugin.id, one.print),
  );
  const tried = new Map<string, LinkedAnswer>();
  const write = async (ticket: string) => {
    try {
      await pluginLinkedYes(plugin.id, ticket);
      tried.set(ticket, "done");
    } catch (problem) {
      tried.set(ticket, triedAs(problem));
    }
  };
  if (asks.length > 0) {
    await waiting(
      askPerson(
        {
          kind: "together",
          plugin: plugin.name,
          files: asks.map(({ path: _path, kind: _kind, print: _print, ...shown }) => shown),
        },
        async (marked) => {
          for (const ticket of marked) await write(ticket);
          const left = marked.filter((ticket) => tried.get(ticket) !== "done");
          if (left.length > 0) throw new LeftOut(left);
        },
        signal,
      ),
    );
    if (tried.size > 0) {
      saidYes(plugin.id);
      for (const one of asks) if (!tried.has(one.ticket)) turnedDown(plugin.id, one.print);
    } else if (!signal?.aborted)
      saidNo(
        plugin.id,
        asks.map((one) => one.print),
      );
  }
  return files.map((one) => ({ path: one.path, answer: endedAs(one, tried) }));
}

function endedAs(one: Among, tried: ReadonlyMap<string, LinkedAnswer>): LinkedAnswer {
  if (one.kind === "settled") return "done";
  if (one.kind === "refused") return whyOf(one.why);
  return tried.get(one.ticket) ?? "declined";
}

export function proposes(plugin: OpenPlugin, allowed: () => boolean): Methods {
  const asks = (method: string, permission: string): Methods => ({
    [method]: {
      permission,
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, async () => {
          const items = await changed(plugin, allowed, method, args, signal, waiting);
          const done = items.some((one) => one.answer === "done");
          return { answer: done ? "done" : "declined", items };
        }),
    },
  });
  return {
    ...asks(PROPOSE_METHOD, "linked.write"),
    ...asks(RESOLVE_METHOD, "linked.resolve"),
    [KEEP_METHOD]: {
      permission: "agents.resolve",
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, async () => {
          const [kept] = await changed(
            plugin,
            allowed,
            KEEP_METHOD,
            args,
            signal,
            waiting,
            pluginAgentsYes,
            (answer) => [{ path: "", answer }],
          );
          return { answer: kept?.answer === "done" ? "done" : "declined" };
        }),
    },
  };
}
