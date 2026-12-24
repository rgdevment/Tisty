import type { OpenPlugin } from "../api/pluginOpened";
import { pluginLinkedApprove } from "../api/plugins";
import { askPerson, oneAtATime, reached, type Target } from "./asking";
import type { Methods, Waiting } from "./bridge";
import { type Hand, handless } from "./gesture";
import { called, checks, linkedOf } from "./methods";

export const ASK_METHOD = "linked.ask";

interface Resolved extends Target {
  readonly approved: boolean;
}

// A no stands until Tisty opens again, so a plugin cannot wear the person down: one no to the whole question
// closes it for every name, and a name left unmarked is not asked for again.
const refusing = new Set<string>();
const unmarked = new Set<string>();
const keyOf = (plugin: string, pattern: string) => `${plugin} ${pattern}`;

export const forgetDeclined = () => {
  refusing.clear();
  unmarked.clear();
};

// Taken back by the person, it is not asked for again until Tisty opens: the plugin does not undo what they did.
export function takenBack(plugin: string, pattern: string): void {
  unmarked.add(keyOf(plugin, pattern));
}

const wide = (pattern: string) => pattern.includes("*");

// Whole folders first: what reaches the most is never left below the fold.
const widestFirst = (one: Target, other: Target) =>
  Number(wide(other.pattern)) - Number(wide(one.pattern));

// By character code, as the patterns are paths: the order is the same whatever language the machine speaks.
const byCode = (one: string, other: string) => Number(one > other) - Number(one < other);

async function askedOnce(
  plugin: OpenPlugin,
  hand: Hand,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
) {
  const claimed = hand.claimToAsk();
  const resolved = (await called(plugin.id, ASK_METHOD, args, signal)) as Resolved[];
  const had = resolved.filter((one) => one.approved).map((one) => one.pattern);
  const targets = resolved.filter(
    (one) => !one.approved && !unmarked.has(keyOf(plugin.id, one.pattern)),
  );
  if (targets.length === 0) return { answer: had.length > 0 ? "done" : "declined", approved: had };
  if (refusing.has(plugin.id)) return { answer: "declined", approved: had };
  if (!(await claimed)?.()) throw handless();
  let failed = false;
  const marked = await waiting(
    askPerson(
      {
        kind: "targets",
        plugin: plugin.name,
        from: plugin,
        granted: plugin.granted,
        targets: [...targets].sort(widestFirst),
      },
      (marked) =>
        pluginLinkedApprove(plugin.id, marked).catch((problem) => {
          failed = true;
          throw problem;
        }),
      signal,
    ),
  );
  if (!marked) {
    if (!signal?.aborted) {
      if (!failed) refusing.add(plugin.id);
      hand.refused();
    }
    return { answer: failed ? "failed" : "declined", approved: had };
  }
  hand.agreed();
  const given = targets.filter((one) => reached(one, marked)).map((one) => one.pattern);
  for (const { pattern } of targets)
    if (!given.includes(pattern)) unmarked.add(keyOf(plugin.id, pattern));
  return { answer: "done", approved: [...had, ...given].sort(byCode) };
}

// The plugin learns which names it may use, never where they are: the place is shown to the person alone.
export function asksTargets(plugin: OpenPlugin, hand: Hand): Methods {
  const run = (args: unknown, signal?: AbortSignal, waiting?: Waiting) =>
    oneAtATime(plugin.id, () => askedOnce(plugin, hand, args, signal, waiting));
  return {
    [ASK_METHOD]: { permission: linkedOf(plugin), patient: true, run },
    ...checks(plugin),
  };
}
