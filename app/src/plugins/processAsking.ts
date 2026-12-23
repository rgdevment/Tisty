import type { HookTried, OpenPlugin, ProcessEnded } from "tisty-api";
import { callToken, pluginAgentsTry, pluginCancel, pluginProcessYes } from "../api/plugins";
import { askPerson, oneAtATime, type ProcessAsked } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import type { Hand } from "./gesture";
import { called, refused } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes } from "./noes";

export const RUN_METHOD = "processes.run";
export const TRY_METHOD = "agents.runHook";

const DECLINED: ProcessEnded = {
  answer: "declined",
  code: null,
  error: null,
  timedOut: false,
  tookMs: null,
};

interface Ran {
  readonly code: number | null;
  readonly said: string;
  readonly timedOut: boolean;
  readonly tookMs: number;
}

type Shown = Omit<ProcessAsked, "kind" | "plugin" | "hook">;
type Looked<T> = { readonly ticket: string; readonly print: string } & T;

// How a method shows what runs, starts it at the yes and tells its end.
interface Kind<T extends Shown, R extends Ran, E> {
  readonly method: string;
  readonly declined: E;
  asked(shown: T): Shown & Pick<ProcessAsked, "hook">;
  yes(plugin: string, ticket: string, call: string): Promise<R>;
  ended(ran: R): E;
}

const endedOf = ({ code, said, timedOut, tookMs }: Ran): ProcessEnded => ({
  answer: "done",
  error: said,
  code,
  timedOut,
  tookMs,
});

const SCRIPT: Kind<Shown, Ran, ProcessEnded> = {
  method: RUN_METHOD,
  declined: DECLINED,
  asked: (shown) => shown,
  yes: (plugin, ticket, call) => pluginProcessYes(plugin, ticket, call),
  ended: endedOf,
};

const HOOK: Kind<
  Shown & { readonly distro: string | null },
  Ran & { readonly missing: string | null },
  HookTried
> = {
  method: TRY_METHOD,
  declined: { ...DECLINED, needs: null },
  asked: ({ distro, ...shown }) => ({ ...shown, hook: { distro } }),
  yes: (plugin, ticket, call) => pluginAgentsTry(plugin, ticket, call),
  ended: (ran) => ({ ...endedOf(ran), needs: ran.missing }),
};

// The run belongs to the call: once the plugin goes away, whatever still runs is stopped.
function ran<R>(
  plugin: string,
  start: (call: string) => Promise<R>,
  signal?: AbortSignal,
): Promise<R> {
  const call = callToken();
  const stop = () => void pluginCancel(plugin, call).catch(() => undefined);
  const running = start(call);
  if (signal?.aborted) stop();
  signal?.addEventListener("abort", stop, { once: true });
  return running.catch(refused).finally(() => signal?.removeEventListener("abort", stop));
}

async function askedToRun<T extends Shown, R extends Ran, E>(
  kind: Kind<T, R, E>,
  plugin: OpenPlugin,
  hand: Hand,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
): Promise<E> {
  const claim = await hand.claimToAsk();
  if (!claim) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return kind.declined;
  const looked = (await called(plugin.id, kind.method, args, signal)) as Looked<T>;
  const { ticket, print, ...shown } = looked;
  if (saidNoTo(plugin.id, print)) return kind.declined;
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw new BridgeRefusal("denied");
  const question = {
    ...kind.asked(shown as unknown as T),
    kind: "process",
    plugin: plugin.name,
    from: plugin,
  } as const;
  const yes = await waiting(askPerson(question, async () => undefined, signal));
  if (!yes) {
    if (!signal?.aborted) {
      saidNo(plugin.id, print);
      hand.refused();
    }
    return kind.declined;
  }
  saidYes(plugin.id);
  const start = (call: string) => kind.yes(plugin.id, ticket, call);
  const ended = await waiting(ran(plugin.id, start, signal));
  // The plugin hears of the yes only now, so its room for one more question starts here, and one cut short leaves none.
  if (ended.code !== null) hand.agreed();
  return kind.ended(ended);
}

// Asked for on every run and never remembered: the person reads the whole script each time it is to run.
export const runs = (plugin: OpenPlugin, hand: Hand): Methods => ({
  [RUN_METHOD]: {
    permission: "processes.run",
    patient: true,
    run: (args, signal, waiting) =>
      oneAtATime(plugin.id, () => askedToRun(SCRIPT, plugin, hand, args, signal, waiting)),
  },
  [TRY_METHOD]: {
    permission: "agents.hooks",
    patient: true,
    run: (args, signal, waiting) =>
      oneAtATime(plugin.id, () => askedToRun(HOOK, plugin, hand, args, signal, waiting)),
  },
});
