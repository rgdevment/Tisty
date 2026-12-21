import type { OpenPlugin } from "tisty-api";
import { pluginLinkedYes } from "../api/plugins";
import { askPerson, oneAtATime, type WriteAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import { called } from "./methods";

export const PROPOSE_METHOD = "linked.propose";
export const RESOLVE_METHOD = "linked.resolve";
// So many noes in a row say it all: past them the plugin asks for nothing more until Tisty opens again.
export const NOES_IN_A_ROW = 3;

type Looked =
  | { kind: "settled" }
  | ({ kind: "ask"; ticket: string; print: string } & Omit<WriteAsked, "kind" | "plugin">);

// The very change the person said no to is not asked for again; one that differs may be.
const declined = new Set<string>();
const noes = new Map<string, number>();

export const forgetNoes = () => {
  declined.clear();
  noes.clear();
};

// Rust hands the change to the window alone: the plugin learns how it ended, never what the file held.
async function changed(
  plugin: OpenPlugin,
  allowed: () => boolean,
  method: string,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
): Promise<boolean> {
  if (!allowed()) throw new BridgeRefusal("denied");
  const said = noes.get(plugin.id) ?? 0;
  if (said >= NOES_IN_A_ROW) return false;
  const looked = (await called(plugin.id, method, args, signal)) as Looked;
  if (looked.kind === "settled") return true;
  const { ticket, print, ...shown } = looked;
  const change = `${plugin.id} ${print}`;
  // A command may have ended while Rust looked.
  if (!allowed()) throw new BridgeRefusal("denied");
  if (declined.has(change)) return false;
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
  if (yes) {
    noes.delete(plugin.id);
    return true;
  }
  if (!signal?.aborted) {
    // Closed after a yes that could not be done: the person wanted it, so the same change may be asked for again.
    if (!failed) declined.add(change);
    noes.set(plugin.id, said + 1);
  }
  return false;
}

export function proposes(plugin: OpenPlugin, allowed: () => boolean): Methods {
  const asks = (method: string, permission: string, done: string): Methods => ({
    [method]: {
      permission,
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, async () => ({
          answer: (await changed(plugin, allowed, method, args, signal, waiting))
            ? done
            : "declined",
        })),
    },
  });
  return {
    ...asks(PROPOSE_METHOD, "linked.write", "written"),
    ...asks(RESOLVE_METHOD, "linked.resolve", "done"),
  };
}
