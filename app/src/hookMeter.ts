import { invoke } from "@tauri-apps/api/core";
import { useEffect, useSyncExternalStore } from "react";
import { AGENTS_CHANGED } from "./agentsSync";
import { type Counted, fill, locale, perCount, t, type Word } from "./locales";
import { stored } from "./stored";

export type Outcome =
  | "ran"
  | "failed"
  | "timed-out"
  | "cut-by-agent"
  | "changed"
  | "unregistered"
  | "not-allowed"
  | "no-interpreter"
  | "not-started"
  | "distro-unread"
  | "turned-off";

export interface Times {
  readonly calls: number;
  readonly timed: number;
  readonly typicalMs: number | null;
  readonly slowMs: number | null;
  readonly slowShare: number | null;
  readonly timeoutS: number | null;
  readonly unchecked: number;
}

export interface Counts {
  readonly timedOut: number;
  readonly cutByAgent: number;
  readonly failed: number;
  readonly changed: number;
  readonly noInterpreter: number;
  readonly notStarted: number;
  readonly unregistered: number;
  readonly distroUnread: number;
  readonly notAllowed: number;
  readonly turnedOff: number;
  readonly published: number;
}

export interface Part extends Times {
  readonly name: string | null;
}

export interface Warning {
  readonly slow: boolean;
  readonly unchecked: number;
  readonly most: Outcome | null;
  readonly last: string | null;
}

export interface Meter extends Times {
  readonly hook: string;
  readonly file: string | null;
  readonly counts: Counts;
  readonly tools: readonly Part[];
  readonly seats: readonly Part[];
  /** By the yes each call ran under; empty with one version or none known. */
  readonly versions: readonly Part[];
  /** The version the latest call that said one ran under. */
  readonly version: string | null;
  readonly last: string;
  readonly warning: Warning | null;
}

const COUNTED: readonly (readonly [keyof Counts, Counted])[] = [
  ["timedOut", "hookMeterTimedOut"],
  ["cutByAgent", "hookMeterCutByAgent"],
  ["failed", "hookMeterFailed"],
  ["changed", "hookMeterChanged"],
  ["noInterpreter", "hookMeterNoInterpreter"],
  ["notStarted", "hookMeterNotStarted"],
  ["unregistered", "hookMeterUnregistered"],
  ["distroUnread", "hookMeterDistroUnread"],
  ["notAllowed", "hookMeterNotAllowed"],
  ["turnedOff", "hookMeterTurnedOff"],
  ["published", "hookMeterPublished"],
];

const REASON: Partial<Record<Outcome, Word>> = {
  failed: "hookMeterWhyFailed",
  "timed-out": "hookMeterWhyTimedOut",
  "cut-by-agent": "hookMeterWhyCutByAgent",
  changed: "hookMeterWhyChanged",
  unregistered: "hookMeterWhyUnregistered",
  "no-interpreter": "hookMeterWhyNoInterpreter",
  "not-started": "hookMeterWhyNotStarted",
  "distro-unread": "hookMeterWhyDistroUnread",
};

// One read for every row: a hook on every tool leaves thousands of lines in a month.
let meters: readonly Meter[] = [];
let asking: Promise<void> | null = null;
const told = new Set<() => void>();

export const lookMeters = (): Promise<void> => {
  asking ??= invoke<Meter[]>("agent_hook_meters")
    .then((now) => {
      meters = Array.isArray(now) ? now : [];
      for (const one of told) one();
    })
    .catch(() => undefined)
    .finally(() => {
      asking = null;
    });
  return asking;
};

const subscribe = (change: () => void) => {
  told.add(change);
  return () => {
    told.delete(change);
  };
};

export function useMeters(): readonly Meter[] {
  const now = useSyncExternalStore(subscribe, () => meters);
  useEffect(() => {
    const again = () => void lookMeters();
    again();
    window.addEventListener(AGENTS_CHANGED, again);
    window.addEventListener("focus", again);
    return () => {
      window.removeEventListener(AGENTS_CHANGED, again);
      window.removeEventListener("focus", again);
    };
  }, []);
  return now;
}

export const meterOf = (all: readonly Meter[], hook: string): Meter | undefined =>
  all.find((one) => one.hook === hook);

export const seconds = (ms: number): string =>
  `${new Intl.NumberFormat(locale(), { maximumFractionDigits: ms < 10_000 ? 1 : 0 }).format(ms / 1000)} s`;

const percent = (share: number): string =>
  new Intl.NumberFormat(locale(), { style: "percent", maximumFractionDigits: 0 }).format(share);

export const timesSaid = (times: Times): string => {
  const said = [perCount("hookMeterCalls", times.calls)];
  if (times.typicalMs !== null && times.slowMs !== null)
    said.push(fill("hookMeterTimes", seconds(times.typicalMs), seconds(times.slowMs)));
  if (times.timeoutS !== null) said.push(fill("hookMeterDeadline", String(times.timeoutS)));
  return said.join(" · ");
};

export const countsSaid = (counts: Counts): string[] =>
  COUNTED.filter(([key]) => counts[key] > 0).map(([key, word]) => perCount(word, counts[key]));

export const warningSaid = (meter: Meter): string[] => {
  const warning = meter.warning;
  if (!warning) return [];
  const said: string[] = [];
  if (warning.slow && meter.slowShare !== null)
    said.push(fill("hookMeterSlow", percent(meter.slowShare)));
  if (warning.unchecked > 0) {
    const reason = warning.most ? REASON[warning.most] : undefined;
    const count = perCount("hookMeterUnchecked", warning.unchecked);
    said.push(reason ? fill("hookMeterMostly", count, t(reason)) : count);
  }
  return said;
};

export const quietKey = (meter: Meter): string => {
  const warning = meter.warning;
  if (!warning) return "";
  const slow = warning.slow
    ? `slow:${Math.floor((meter.slowShare ?? 0) * 10)}:${meter.timeoutS ?? ""}`
    : "";
  return [meter.hook, slow, warning.most ?? "", warning.last ?? ""].join("|");
};

export const quieted = stored<{ said: string[] }>("tisty.hooks.meterQuieted", (kept) => ({
  said: Array.isArray(kept.said) ? kept.said.filter((one) => typeof one === "string") : [],
}));

export const unheard = (all: readonly Meter[], quiet: readonly string[]): Meter[] =>
  all.filter((one) => one.file && one.warning && !quiet.includes(quietKey(one)));

export const quiet = (all: readonly Meter[], hushed: readonly Meter[]) => {
  const standing = new Set(all.filter((one) => one.warning).map(quietKey));
  const kept = quieted.current().said.filter((key) => standing.has(key));
  quieted.put({ said: [...new Set([...kept, ...hushed.map(quietKey)])] });
};
