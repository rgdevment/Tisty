import type { HookMeter, MeterDay, MeterPart, MeterScorePart } from "tisty-api";

const SPARK_DAYS = 3;
const WINDOW_DAYS = 30;

export interface Bar extends MeterDay {
  readonly starts: boolean;
}

const dayKey = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

/** The calls of each of the last days, with a mark on the one its version of now began. */
export function calendar({ days, score }: HookMeter, now = new Date()): Bar[] {
  const by = new Map(days.map((one) => [one.day, one]));
  const since = score?.sinceAt ? dayKey(new Date(score.sinceAt)) : null;
  const bars = Array.from({ length: WINDOW_DAYS }, (_, at): Bar => {
    const back = WINDOW_DAYS - 1 - at;
    const day = dayKey(new Date(now.getFullYear(), now.getMonth(), now.getDate() - back));
    const { calls = 0, unchecked = 0, acted = 0 } = by.get(day) ?? {};
    return { day, calls, unchecked, acted, starts: false };
  });
  // A mark only where an earlier version ran before it in the window.
  const at = since === null ? -1 : bars.findIndex((one) => one.day === since);
  const starts = at > 0 && bars.slice(0, at).some((one) => one.calls > 0);
  return starts ? bars.map((one, n) => (n === at ? { ...one, starts } : one)) : bars;
}

export const hasSpark = (meter: HookMeter): boolean =>
  meter.days.filter((one) => one.calls > 0).length >= SPARK_DAYS;

/** How long the version of now takes, or all of them when it is not known. */
export const timesOf = (meter: HookMeter): Omit<MeterPart, "name"> =>
  meter.versions.find((one) => one.name !== null && one.name === meter.version) ?? meter;

export const weakestOf = (parts: readonly MeterScorePart[]): MeterScorePart | null =>
  parts
    .filter((part) => part.grade !== null)
    .reduce<MeterScorePart | null>(
      (low, part) => (low === null || (part.grade ?? 5) < (low.grade ?? 5) ? part : low),
      null,
    );
