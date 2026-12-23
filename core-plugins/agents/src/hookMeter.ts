import type {
  MeterAdvice as Advice,
  MeterCounts as Counts,
  MeterDay as Day,
  HookEvent,
  HookTools,
  HookMeter as Meter,
  MeterOutcome as Outcome,
  MeterPart as Part,
  MeterPartKind as PartKind,
  MeterRest as Rest,
  MeterScorePart as ScorePart,
  MeterSignal as Signal,
  MeterSignalKind as SignalKind,
  MeterSlow as Slow,
  MeterTool as Tool,
} from "tisty-api";
import { hookAgentNamed } from "./assistants";
import { numbered, stamped } from "./format";
import { TOOLS_WORD } from "./hookWords";
import { type Counted, fill, locale, perCount, t, type Word } from "./locales";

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

const seconds = (ms: number): string =>
  `${new Intl.NumberFormat(locale(), { maximumFractionDigits: ms < 10_000 ? 1 : 0 }).format(ms / 1000)} s`;

const percent = (share: number): string =>
  new Intl.NumberFormat(locale(), { style: "percent", maximumFractionDigits: 0 }).format(share);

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

const LITTLE_USE = 20;
const SPARK_DAYS = 3;
const WINDOW_DAYS = 30;

const PART_WORD: Record<PartKind, Word> = {
  reliable: "hookPartReliable",
  effect: "hookPartEffect",
  fast: "hookPartFast",
  fits: "hookPartFits",
};

export const partNamed = (kind: PartKind): string => t(PART_WORD[kind]);

const SIGNAL_WORD: Record<SignalKind, Word> = {
  secret: "hookSafeSecret",
  fetched: "hookSafeFetched",
  network: "hookSafeNetwork",
  credentials: "hookSafeCreds",
  "third-party": "agentHookFoundThirdParty",
};

export const signalSaid = (signal: Signal): string => t(SIGNAL_WORD[signal.kind]);

const ADVICE_WORD: Record<Exclude<Advice, "narrow">, Word> = {
  verify: "hookDoVerify",
  faster: "hookDoFaster",
  deadline: "hookDoDeadline",
  reason: "hookDoReason",
  leave: "hookDoLeave",
};

const familyNamed = (family: string | undefined): string =>
  family && family in TOOLS_WORD ? t(TOOLS_WORD[family as HookTools]) : (family ?? "");

export const adviceSaid = (part: ScorePart): string | null => {
  if (!part.advice) return null;
  if (part.advice === "narrow") return part.to ? fill("hookDoNarrow", familyNamed(part.to)) : null;
  return t(ADVICE_WORD[part.advice]);
};

const stoppedWord = (event: HookEvent | undefined): Counted =>
  event === "stop" ? "hookFactHandedBack" : "hookFactStopped";

export const versionGraded = (meter: Meter, name: string | null): string | null => {
  const graded = meter.score?.versions.find((one) => one.version === name);
  if (!graded) return null;
  return graded.grade === null
    ? t("hookVersionNoGrade")
    : fill("hookScoreOf", String(graded.grade));
};

const currentTimes = (meter: Meter): Omit<Part, "name"> =>
  meter.versions.find((one) => one.name !== null && one.name === meter.version) ?? meter;

export const partSaid = (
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
      return full && times.timeoutSeconds !== null
        ? `${said} ${fill("hookFastDeadline", String(times.timeoutSeconds))}`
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

const lasted = (ms: number): string => {
  if (ms < 60_000) return seconds(ms);
  const all = Math.round(ms / 1000);
  const hours = Math.floor(all / 3600);
  const minutes = Math.floor((all % 3600) / 60);
  if (hours > 0)
    return minutes > 0 ? `${unit(hours, "hour")} ${unit(minutes, "minute")}` : unit(hours, "hour");
  const rest = all % 60;
  return rest > 0 ? `${unit(minutes, "minute")} ${unit(rest, "second")}` : unit(minutes, "minute");
};

const dayAndMonth = (iso: string): string =>
  new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short" }).format(new Date(iso));

export const factsSaid = (meter: Meter, event?: HookEvent): string[] => {
  const said = [perCount("hookFactRan", meter.ran)];
  if (meter.acted > 0) said.push(perCount(stoppedWord(event), meter.acted));
  if (meter.totalMs > 0) said.push(fill("hookFactAdded", lasted(meter.totalMs)));
  said.push(fill("hookFactSince", dayAndMonth(meter.firstAt)));
  return said;
};

export const toolSaid = (tool: Tool, event?: HookEvent): string =>
  [
    tool.name ?? t("hookMeterNoTool"),
    perCount("hookFactRan", tool.ran),
    lasted(tool.totalMs),
    ...(tool.acted > 0 ? [perCount(stoppedWord(event), tool.acted)] : []),
  ].join(" · ");

export const restSaid = (rest: Rest): string =>
  perCount("hookMoreRest", rest.tools, {
    name: `${perCount("hookFactRan", rest.calls)}, ${lasted(rest.totalMs)}`,
  });

export const slowSaid = (slow: Slow, event?: HookEvent, now = new Date()): string =>
  [
    seconds(slow.tookMs),
    slow.tool ?? t("hookMeterNoTool"),
    stamped(slow.at, now),
    ...(slow.acted ? [t(event === "stop" ? "hookSlowHandedBack" : "hookSlowStopped")] : []),
  ].join(" · ");

const dayKey = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

export interface Bar extends Day {
  readonly starts: boolean;
}

export const calendar = (meter: Meter, now = new Date()): Bar[] => {
  const by = new Map(meter.days.map((one) => [one.day, one]));
  const since = meter.score?.sinceAt ? dayKey(new Date(meter.score.sinceAt)) : null;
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

export const sparkShown = (meter: Meter): boolean =>
  meter.days.filter((one) => one.calls > 0).length >= SPARK_DAYS;
