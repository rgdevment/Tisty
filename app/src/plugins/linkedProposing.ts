import type { OpenPlugin } from "tisty-api";
import { pluginLinkedYes } from "../api/plugins";
import { askPerson, oneAtATime, type WriteAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import type { Hand } from "./gesture";
import { called } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes } from "./noes";

export const PROPOSE_METHOD = "linked.propose";
export const RESOLVE_METHOD = "linked.resolve";

type Looked =
  | { kind: "settled" }
  | ({ kind: "ask"; ticket: string; print: string } & Omit<WriteAsked, "kind" | "plugin">);

// Rust hands the change to the window alone: the plugin learns how it ended, never what the file held.
async function changed(
  plugin: OpenPlugin,
  hand: Hand,
  method: string,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
): Promise<boolean> {
  const claim = await hand.claimToAsk();
  if (!claim) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return false;
  const looked = (await called(plugin.id, method, args, signal)) as Looked;
  if (looked.kind === "settled") return true;
  const { ticket, print, ...shown } = looked;
  if (saidNoTo(plugin.id, print)) return false;
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw new BridgeRefusal("denied");
  let failed = false;
  const yes = await waiting(
    askPerson(
      { ...shown, kind: "write", plugin: plugin.name, from: plugin },
      () =>
        pluginLinkedYes(plugin.id, ticket).catch((problem) => {
          failed = true;
          throw problem;
        }),
      signal,
    ),
  );
  if (yes) {
    saidYes(plugin.id);
    hand.agreed();
  } else if (!signal?.aborted) {
    saidNo(plugin.id, print, failed);
    hand.refused();
  }
  return yes !== null;
}

export function proposes(plugin: OpenPlugin, hand: Hand): Methods {
  const asks = (method: string, permission: string, done: string): Methods => ({
    [method]: {
      permission,
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, async () => ({
          answer: (await changed(plugin, hand, method, args, signal, waiting)) ? done : "declined",
        })),
    },
  });
  return {
    ...asks(PROPOSE_METHOD, "linked.write", "written"),
    ...asks(RESOLVE_METHOD, "linked.resolve", "done"),
  };
}
