import type { OpenPlugin } from "tisty-api";
import { pluginLinkedApprove, pluginLinkedWithdraw } from "../api/plugins";
import { askPerson, reached, type Target } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import { called } from "./methods";

export const ASK_METHOD = "linked.ask";
const LINKED = ["linked.status", "linked.read", "linked.write", "linked.resolve"] as const;

interface Resolved extends Target {
  readonly approved: boolean;
}

// A no stands until Tisty opens again, so a plugin cannot wear the person down: one no to the whole question
// closes it for every name, and a name left unmarked is not asked for again.
const refusing = new Set<string>();
const unmarked = new Set<string>();
// One question of a plugin at a time, whichever of its frames asks, until what it approved is written.
const asking = new Set<string>();
const keyOf = (plugin: string, pattern: string) => `${plugin} ${pattern}`;

export const forgetDeclined = () => {
  refusing.clear();
  unmarked.clear();
};

// Taken back by the person, it is not asked for again until Tisty opens: the plugin does not undo what they did.
export async function withdraws(plugin: string, pattern: string): Promise<void> {
  await pluginLinkedWithdraw(plugin, pattern);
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
  allowed: () => boolean,
  args: unknown,
  signal?: AbortSignal,
  waiting: Waiting = (asked) => asked,
) {
  const resolved = (await called(plugin.id, ASK_METHOD, args, signal)) as Resolved[];
  const had = resolved.filter((one) => one.approved).map((one) => one.pattern);
  const targets = resolved.filter(
    (one) => !one.approved && !unmarked.has(keyOf(plugin.id, one.pattern)),
  );
  if (targets.length === 0 || refusing.has(plugin.id)) return { approved: had };
  if (!allowed()) throw new BridgeRefusal("denied");
  const marked = await waiting(
    askPerson(
      {
        kind: "targets",
        plugin: plugin.name,
        granted: plugin.granted,
        targets: [...targets].sort(widestFirst),
      },
      (marked) => pluginLinkedApprove(plugin.id, marked),
      signal,
    ),
  );
  if (!marked) {
    if (!signal?.aborted) refusing.add(plugin.id);
    return { approved: had };
  }
  const given = targets.filter((one) => reached(one, marked)).map((one) => one.pattern);
  for (const { pattern } of targets)
    if (!given.includes(pattern)) unmarked.add(keyOf(plugin.id, pattern));
  return { approved: [...had, ...given].sort(byCode) };
}

// The plugin learns which names it may use, never where they are: the place is shown to the person alone.
export function asksTargets(plugin: OpenPlugin, allowed: () => boolean): Methods {
  const run = async (args: unknown, signal?: AbortSignal, waiting?: Waiting) => {
    if (asking.has(plugin.id)) throw new BridgeRefusal("busy");
    asking.add(plugin.id);
    try {
      return await askedOnce(plugin, allowed, args, signal, waiting);
    } finally {
      asking.delete(plugin.id);
    }
  };
  const permission = LINKED.find((one) => plugin.granted.includes(one)) ?? LINKED[0];
  return { [ASK_METHOD]: { permission, patient: true, run } };
}
