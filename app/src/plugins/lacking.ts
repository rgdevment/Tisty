import { useSyncExternalStore } from "react";
import type { Lacks } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginStanding } from "../api/plugins";

export interface Lacking {
  readonly plugin: string;
  readonly method: string;
  readonly option: string;
  readonly path?: string;
  readonly lacks: Lacks;
}

const MOST_WATCHED = 32;
const NOTIFICATIONS = "notifications";
// What a call lacks when no click, key or command of the person is behind it: no permission gives it.
export const GESTURE = "gesture";
export const HOSTS = "hosts";

// The person silenced them, in Tisty or in the system: the plugin is told, and they are not asked again.
export const silenced = (lacks: Lacks) => lacks.permission === NOTIFICATIONS;

let shown: readonly Lacking[] = [];
const listeners = new Set<() => void>();
const said = new Set<string>();
const keyOf = ({ plugin, option, lacks }: Lacking) =>
  JSON.stringify([plugin, lacks.by, lacks.permission, option]);

const toldAt = new Map<string, number>();
let turns = 0;
const answers = new Map<string, Map<string, Asked>>();
interface Asked {
  readonly method: string;
  readonly path?: string;
  readonly permission: string;
  readonly ask: Lacks["ask"] | null;
}
const hearing = new Map<string, Set<() => void>>();

function changed(next: readonly Lacking[]) {
  shown = next;
  for (const one of listeners) one();
}

export const forgetLacking = () => {
  said.clear();
  answers.clear();
  changed([]);
};

export function tellsLacking(one: Lacking) {
  const { by, ask } = one.lacks;
  if (by === "nowhere" || (by === "person" && ask === "never") || silenced(one.lacks)) return;
  const key = keyOf(one);
  if (said.has(key)) return;
  if (!shown.some((other) => keyOf(other) === key)) changed([...shown, one]);
  // Only the first of each plugin is drawn: one that waits behind it is told to nobody yet.
  const drawn = shown.find((other) => other.plugin === one.plugin);
  if (!drawn || keyOf(drawn) !== key) return;
  turns += 1;
  toldAt.set(one.plugin, turns);
}

/** Asked at the end: whether, since then, the person was told of a permission this plugin lacks. */
export const lackingSince = (plugin: string): (() => boolean) => {
  const from = turns;
  return () => (toldAt.get(plugin) ?? 0) > from;
};

const without = (gone: (one: Lacking) => boolean) => {
  if (shown.some(gone)) changed(shown.filter((one) => !gone(one)));
};

export function dismissLacking(one: Lacking) {
  said.add(keyOf(one));
  without((other) => other === one);
}

const of = (plugin: string, lacks: Lacks) => (one: Lacking) =>
  one.plugin === plugin && one.lacks.by === lacks.by && one.lacks.permission === lacks.permission;

export function answeredLacking(plugin: string, lacks: Lacks) {
  for (const one of shown.filter(of(plugin, lacks))) dismissLacking(one);
}

export function dropsLacking(plugin: string, lacks: Lacks) {
  without(of(plugin, lacks));
}

export function keepsLacking(plugins: readonly OpenPlugin[]) {
  for (const plugin of [...answers.keys()])
    if (!plugins.some((one) => one.id === plugin)) answers.delete(plugin);
  without(({ plugin, lacks }) => {
    const open = plugins.find((one) => one.id === plugin);
    return !open || (lacks.by === "person" && open.granted.includes(lacks.permission));
  });
}

export function useLacking(): readonly Lacking[] {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => shown,
    () => shown,
  );
}

function moved(plugin: string, method: string, path: string | undefined, now: Lacks | null) {
  const all = answers.get(plugin) ?? new Map<string, Asked>();
  const key = `${method} ${path ?? ""}`;
  const before = all.get(key);
  if (!before && (now?.by !== "system" || all.size >= MOST_WATCHED)) return false;
  const ask = now?.ask ?? null;
  const permission = before?.permission ?? now?.permission ?? method;
  all.set(key, { method, path, permission, ask });
  answers.set(plugin, all);
  if (!before || before.ask === ask) return false;
  const ofSystem = ({ plugin: of, lacks }: Lacking) =>
    of === plugin && lacks.by === "system" && lacks.permission === permission;
  if (ask === null)
    for (const key of [...said]) {
      const [of, by, lacked] = JSON.parse(key) as string[];
      if (of === plugin && by === "system" && lacked === permission) said.delete(key);
    }
  without(ofSystem);
  return true;
}

export function follows(
  plugin: string,
  method: string,
  path: string | undefined,
  now: Lacks | null,
) {
  if (moved(plugin, method, path, now)) tellsChange(plugin);
}

export const tellsChange = (plugin: string) => {
  for (const hear of hearing.get(plugin) ?? []) hear();
};

export function onChange(plugin: string, hear: () => void): () => void {
  const all = hearing.get(plugin) ?? new Set();
  all.add(hear);
  hearing.set(plugin, all);
  return () => {
    all.delete(hear);
    if (all.size === 0 && hearing.get(plugin) === all) hearing.delete(plugin);
  };
}

export async function lookAgain(): Promise<void> {
  for (const [plugin, all] of [...answers]) {
    let any = false;
    for (const { method, path } of [...all.values()]) {
      const now = await pluginStanding(plugin, method, path).catch(() => undefined);
      if (now !== undefined && moved(plugin, method, path, now)) any = true;
    }
    if (any) tellsChange(plugin);
  }
}
