import type { OpenPlugin, ProcessEnded } from "tisty-api";
import { callToken, pluginCancel, pluginProcessYes } from "../api/plugins";
import { askPerson, oneAtATime, type ProcessAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import type { Hand } from "./gesture";
import { called, refused } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes } from "./noes";

export const RUN_METHOD = "processes.run";

const DECLINED: ProcessEnded = {
  answer: "declined",
  code: null,
  error: null,
  timedOut: false,
  tookMs: null,
};

type Looked = { ticket: string; print: string } & Omit<ProcessAsked, "kind" | "plugin">;

// The run belongs to the call: once the plugin goes away, whatever still runs is stopped.
function ran(plugin: string, ticket: string, signal?: AbortSignal) {
  const call = callToken();
  const stop = () => void pluginCancel(plugin, call).catch(() => undefined);
  const running = pluginProcessYes(plugin, ticket, call);
  if (signal?.aborted) stop();
  signal?.addEventListener("abort", stop, { once: true });
  return running.catch(refused).finally(() => signal?.removeEventListener("abort", stop));
}

async function askedToRun(
  plugin: OpenPlugin,
  hand: Hand,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
): Promise<ProcessEnded> {
  const claim = await hand.claimToAsk();
  if (!claim) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return DECLINED;
  const { ticket, print, ...shown } = (await called(plugin.id, RUN_METHOD, args, signal)) as Looked;
  if (saidNoTo(plugin.id, print)) return DECLINED;
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw new BridgeRefusal("denied");
  const question = { ...shown, kind: "process", plugin: plugin.name, from: plugin } as const;
  const yes = await waiting(askPerson(question, async () => undefined, signal));
  if (!yes) {
    if (!signal?.aborted) {
      saidNo(plugin.id, print);
      hand.refused();
    }
    return DECLINED;
  }
  saidYes(plugin.id);
  const ended = await waiting(ran(plugin.id, ticket, signal));
  // The plugin hears of the yes only now, so its room for one more question starts here, and one cut short leaves none.
  if (ended.code !== null) hand.agreed();
  const { said: error, ...how } = ended;
  return { answer: "done", error, ...how };
}

// Asked for on every run and never remembered: the person reads the whole script each time it is to run.
export function runs(plugin: OpenPlugin, hand: Hand): Methods {
  return {
    [RUN_METHOD]: {
      permission: "processes.run",
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin.id, () => askedToRun(plugin, hand, args, signal, waiting)),
    },
  };
}
