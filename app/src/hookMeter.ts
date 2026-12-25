import { useEffect, useSyncExternalStore } from "react";
import type {
  MeterDay as Day,
  MeterOutcome as Outcome,
  MeterScorePart as ScorePart,
} from "tisty-api";
import { AGENTS_CHANGED } from "./agentsSync";
import type { Meter, Times } from "./api/agentShapes";
import { agentHookMeters, agentSkillUse } from "./api/linkedFiles";
import { numbered } from "./format";
import { signalSaid, TOOLS_WORD } from "./hookWords";
import { fill, locale, perCount, t, type Word } from "./locales";
import { stored } from "./stored";
import { type HookEvent, type HookTools, hookAgentNamed } from "./userHooks";

export type {
  MeterCounts as Counts,
  MeterDay as Day,
  MeterGraded as Graded,
  MeterOutcome as Outcome,
  MeterRest as Rest,
  MeterScorePart as ScorePart,
  MeterSlow as Slow,
  MeterWait as Wait,
  MeterWhy as Why,
} from "tisty-api";
export type {
  Meter,
  Part,
  Score,
  Signal,
  SignalKind,
  Times,
  Tool,
  Warning,
} from "./api/agentShapes";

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
  asking ??= agentHookMeters()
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

export const seconds = (ms: number): string =>
  `${new Intl.NumberFormat(locale(), { maximumFractionDigits: ms < 10_000 ? 1 : 0 }).format(ms / 1000)} s`;

const percent = (share: number): string =>
  new Intl.NumberFormat(locale(), { style: "percent", maximumFractionDigits: 0 }).format(share);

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

export const LOOK_AT_MOST = 2;

export const lowGrade = (meter: Meter): number | null => {
  const grade = meter.score?.grade ?? null;
  return grade !== null && grade <= LOOK_AT_MOST ? grade : null;
};

// Its own key, so a low grade quieted comes back once another version earns another grade.
export const gradeKey = (meter: Meter): string => {
  const grade = lowGrade(meter);
  return grade === null ? "" : [meter.hook, `grade:${grade}`, meter.version ?? ""].join("|");
};

export const quieted = stored<{ said: string[] }>("tisty.hooks.meterQuieted", (kept) => ({
  said: Array.isArray(kept.said) ? kept.said.filter((one) => typeof one === "string") : [],
}));

// A grade's key stands while measuring is off, so turning it back on does not undo a «Not now».
const keysOf = (meter: Meter): string[] => [
  ...(meter.warning ? [quietKey(meter)] : []),
  ...(lowGrade(meter) !== null ? [gradeKey(meter)] : []),
];

export interface Amiss {
  readonly meter: Meter;
  readonly warned: boolean;
  readonly grade: number | null;
}

export const unheard = (all: readonly Meter[], quiet: readonly string[], graded = false): Amiss[] =>
  all.flatMap((meter) => {
    const warned = Boolean(meter.file && meter.warning) && !quiet.includes(quietKey(meter));
    const low = graded && meter.file ? lowGrade(meter) : null;
    const grade = low !== null && !quiet.includes(gradeKey(meter)) ? low : null;
    return warned || grade !== null ? [{ meter, warned, grade }] : [];
  });

export const quiet = (all: readonly Meter[], hushed: readonly Amiss[]) => {
  const standing = new Set(all.flatMap(keysOf));
  const kept = quieted.current().said.filter((key) => standing.has(key));
  const said = hushed.flatMap((one) => [
    ...(one.warned ? [quietKey(one.meter)] : []),
    ...(one.grade !== null ? [gradeKey(one.meter)] : []),
  ]);
  quieted.put({ said: [...new Set([...kept, ...said])] });
};

let measuring = true;
let askingUse: Promise<void> | null = null;
let usedWritten = 0;
const toldUse = new Set<() => void>();

const heardUse = (now: boolean) => {
  if (now === measuring) return;
  measuring = now;
  for (const one of toldUse) one();
};

// Given the switch just written, it shows at once; a read begun before the write is dropped and read again.
export const lookSkillUse = (written?: boolean): Promise<void> => {
  if (written !== undefined) {
    usedWritten += 1;
    heardUse(written);
  }
  if (askingUse) return askingUse;
  const since = usedWritten;
  askingUse = agentSkillUse()
    .then((on) => {
      if (since === usedWritten) heardUse(on !== false);
    })
    .catch(() => undefined)
    .finally(() => {
      askingUse = null;
      if (since !== usedWritten) void lookSkillUse();
    });
  return askingUse;
};

const subscribeUse = (change: () => void) => {
  toldUse.add(change);
  return () => {
    toldUse.delete(change);
  };
};

export function useSkillUse(): boolean {
  const now = useSyncExternalStore(subscribeUse, () => measuring);
  useEffect(() => {
    const again = () => void lookSkillUse();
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

export const LITTLE_USE = 20;
const WINDOW_DAYS = 30;

const familyNamed = (family: string | undefined): string =>
  family && family in TOOLS_WORD ? t(TOOLS_WORD[family as HookTools]) : (family ?? "");

const currentTimes = (meter: Meter): Times =>
  meter.versions.find((one) => one.name !== null && one.name === meter.version) ?? meter;

const partSaid = (
  part: ScorePart,
  meter: Meter,
  event?: HookEvent,
  full = false,
): string | null => {
  const count = part.count ?? 0;
  switch (part.why) {
    case "all":
      return t(part.kind === "fits" ? "hookFitsAll" : "hookReliableAll");
    case "some":
      return perCount("hookReliableSome", count, { name: numbered(part.of ?? 0) });
    case "published":
      return perCount("hookReliablePublished", count);
    case "on": {
      const on = part.name
        ? perCount("hookEffectOn", count, { name: part.name })
        : perCount(event === "stop" ? "hookEffectHandedBack" : "hookEffectStopped", count);
      const spread =
        part.share && part.share >= 0.005 ? fill("hookEffectSpread", percent(part.share)) : "";
      return spread ? `${on} ${spread}` : on;
    }
    case "spread":
      return fill("hookEffectSpread", percent(part.share ?? 0));
    case "never":
      return perCount("hookEffectNever", count);
    case "early":
      return t("hookEffectEarly");
    case "unseen":
      return t("hookEffectUnseen");
    case "said": {
      const times = currentTimes(meter);
      if (times.typicalMs === null || times.slowMs === null) return null;
      const said = fill("hookFastSaid", seconds(times.typicalMs), seconds(times.slowMs));
      return full && times.timeoutS !== null
        ? `${said} ${fill("hookFastDeadline", String(times.timeoutS))}`
        : said;
    }
    case "narrow":
      return fill("hookFitsNarrow", familyNamed(part.name));
    case "silent":
      return fill("hookFitsSilent", hookAgentNamed(part.name ?? ""));
    case "unasked":
      return fill("hookFitsUnasked", hookAgentNamed(part.name ?? ""));
    case "deaf":
      return perCount("hookFitsDeaf", count);
    case "mute":
      return perCount("hookFitsMute", count);
    case "speaks":
      return t("agentHookFoundSpeaks");
    case "beside":
      return t("agentHookFoundBeside");
    case "few":
      return null;
  }
};

export const weakestSaid = (meter: Meter, event?: HookEvent): string | null => {
  const score = meter.score;
  if (!score) return null;
  if (score.cap === "secret" || score.cap === "fetched") {
    const signal = score.signals?.find((one) => one.kind === score.cap);
    return signal ? signalSaid(signal) : null;
  }
  const weakest = score.parts
    .filter((part) => part.grade !== null)
    .reduce<ScorePart | null>(
      (low, part) => (low === null || (part.grade ?? 5) < (low.grade ?? 5) ? part : low),
      null,
    );
  return weakest ? partSaid(weakest, meter, event) : null;
};

export const waitSaid = (meter: Meter): string => {
  if (meter.ran < LITTLE_USE) return perCount("hookScoreLittle", meter.ran);
  const wait = meter.score?.wait;
  if (!wait || wait.hours >= wait.ofHours) return t("hookScoreNone");
  return `${t("hookScoreNone")} · ${fill("hookScoreWait", numbered(wait.hours), numbered(wait.ofHours))}`;
};

const unit = (many: number, which: "hour" | "minute" | "second"): string =>
  new Intl.NumberFormat(locale(), { style: "unit", unit: which, unitDisplay: "short" }).format(
    many,
  );

export const lasted = (ms: number): string => {
  if (ms < 60_000) return seconds(ms);
  const all = Math.round(ms / 1000);
  const hours = Math.floor(all / 3600);
  const minutes = Math.floor((all % 3600) / 60);
  if (hours > 0)
    return minutes > 0 ? `${unit(hours, "hour")} ${unit(minutes, "minute")}` : unit(hours, "hour");
  const rest = all % 60;
  return rest > 0 ? `${unit(minutes, "minute")} ${unit(rest, "second")}` : unit(minutes, "minute");
};

export const dayKey = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

export interface Bar extends Day {
  readonly starts: boolean;
}

export const calendar = (meter: Meter, now = new Date()): Bar[] => {
  const by = new Map(meter.days.map((one) => [one.day, one]));
  const since = meter.score?.since ? dayKey(new Date(meter.score.since)) : null;
  const bars: Bar[] = [];
  for (let back = WINDOW_DAYS - 1; back >= 0; back--) {
    const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() - back);
    const day = dayKey(at);
    const one = by.get(day);
    bars.push({
      day,
      calls: one?.calls ?? 0,
      unchecked: one?.unchecked ?? 0,
      acted: one?.acted ?? 0,
      starts: false,
    });
  }
  // A mark only where an earlier version ran before it in the window.
  const at = since === null ? -1 : bars.findIndex((one) => one.day === since);
  if (at > 0 && bars.slice(0, at).some((one) => one.calls > 0))
    bars[at] = { ...bars[at], starts: true };
  return bars;
};
