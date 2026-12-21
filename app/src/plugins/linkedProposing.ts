import type { LinkedEnded, OpenPlugin } from "tisty-api";
import { pluginLinkedYes } from "../api/plugins";
import { askPerson, LeftOut, oneAtATime, type WriteAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import { called } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes, turnedDown } from "./noes";

export const PROPOSE_METHOD = "linked.propose";
export const RESOLVE_METHOD = "linked.resolve";

type Ask = { kind: "ask"; ticket: string; print: string } & Omit<WriteAsked, "kind" | "plugin">;
type Looked = { kind: "settled" } | Ask;
type Among = { path: string } & (Looked | { kind: "refused"; why: string });
type Together = { kind: "together"; files: readonly Among[] };

type Ended = LinkedEnded<"yes">["answer"];
interface Said {
  readonly yes: boolean;
  readonly files?: readonly { path: string; answer: Ended }[];
}

const WHY: readonly Ended[] = ["unfit", "too-big", "missing", "denied"];
const whyOf = (code: string): Ended => WHY.find((one) => one === code) ?? "failed";
const triedAs = (problem: unknown): Ended =>
  (problem as { code?: unknown } | undefined)?.code === "changed" ? "changed" : "failed";

function allDeclined(args: unknown): Said["files"] {
  const changes = (args as { changes?: unknown } | null)?.changes;
  if (!Array.isArray(changes)) return undefined;
  return changes.flatMap((one: { path?: unknown } | null) =>
    typeof one?.path === "string" ? [{ path: one.path, answer: "declined" as const }] : [],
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
): Promise<Said> {
  if (!allowed()) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return { yes: false, files: allDeclined(args) };
  const looked = (await called(plugin.id, method, args, signal)) as Looked | Together;
  if (looked.kind === "settled") return { yes: true };
  if (looked.kind === "together") return several(plugin, allowed, looked.files, signal, waiting);
  const { ticket, print, ...shown } = looked;
  // A command may have ended while Rust looked.
  if (!allowed()) throw new BridgeRefusal("denied");
  if (saidNoTo(plugin.id, print)) return { yes: false };
  let failed = false;
  const yes = await waiting(
    askPerson(
      { ...shown, kind: "write", plugin: plugin.name },
      () =>
        pluginLinkedYes(plugin.id, ticket).catch((problem) => {
          failed = true;
          throw problem;
        }),
      signal,
    ),
  );
  if (yes) saidYes(plugin.id);
  else if (!signal?.aborted) saidNo(plugin.id, print, failed);
  return { yes: yes !== null };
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
  const tried = new Map<string, Ended>();
  const write = async (ticket: string) => {
    try {
      await pluginLinkedYes(plugin.id, ticket);
      tried.set(ticket, "yes");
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
          const left = marked.filter((ticket) => tried.get(ticket) !== "yes");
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
  const ended = files.map((one) => ({ path: one.path, answer: endedAs(one, tried) }));
  return { yes: ended.some((one) => one.answer === "yes"), files: ended };
}

function endedAs(one: Among, tried: ReadonlyMap<string, Ended>): Ended {
  if (one.kind === "settled") return "yes";
  if (one.kind === "refused") return whyOf(one.why);
  return tried.get(one.ticket) ?? "declined";
}

export function proposes(plugin: OpenPlugin, allowed: () => boolean): Methods {
  const asks = (method: string, permission: string, done: string): Methods => ({
    [method]: {
      permission,
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, async () => {
          const said = await changed(plugin, allowed, method, args, signal, waiting);
          const files = said.files?.map((one) => ({
            ...one,
            answer: one.answer === "yes" ? done : one.answer,
          }));
          return { answer: said.yes ? done : "declined", ...(files && { files }) };
        }),
    },
  });
  return {
    ...asks(PROPOSE_METHOD, "linked.write", "written"),
    ...asks(RESOLVE_METHOD, "linked.resolve", "done"),
  };
}
