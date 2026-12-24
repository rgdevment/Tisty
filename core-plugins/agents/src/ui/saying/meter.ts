import type {
  MeterAdvice as Advice,
  MeterCounts as Counts,
  HookEvent,
  HookMeter as Meter,
  MeterOutcome as Outcome,
  MeterPartKind as PartKind,
  MeterRest as Rest,
  MeterScorePart as ScorePart,
  MeterSignal as Signal,
  MeterSignalKind as SignalKind,
  MeterSlow as Slow,
  MeterTool as Tool,
} from "tisty-api";
import { hookAgentNamed } from "../../core/assistants.ts";
import { timesOf, weakestOf } from "../../core/hook-meter.ts";
import { numbered, stamped } from "../../words/format.ts";
import type { Counted, Word, Words } from "../../words/index.ts";
import { toolsNamed } from "./hooks.ts";

const LITTLE_USE = 20;
const LEAST_SHARE = 0.005;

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

/** The figures of a hook, when it runs and the words to tell them in. */
export interface Measured {
  readonly meter: Meter;
  readonly event: HookEvent;
  readonly words: Words;
}

const seconds = ({ locale }: Words, ms: number): string =>
  `${new Intl.NumberFormat(locale, { maximumFractionDigits: ms < 10_000 ? 1 : 0 }).format(ms / 1000)} s`;

const percent = ({ locale }: Words, share: number): string =>
  new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 0 }).format(share);

export const countsSaid = (counts: Counts, { perCount }: Words): string[] =>
  COUNTED.filter(([key]) => counts[key] > 0).map(([key, word]) => perCount(word, counts[key]));

export function warningsSaid({ warning, slowShare }: Meter, words: Words): string[] {
  if (!warning) return [];
  const said: string[] = [];
  if (warning.slow && slowShare !== null)
    said.push(words.fill("hookMeterSlow", percent(words, slowShare)));
  if (warning.unchecked > 0) {
    const reason = warning.most ? REASON[warning.most] : undefined;
    const count = words.perCount("hookMeterUnchecked", warning.unchecked);
    said.push(reason ? words.fill("hookMeterMostly", count, words.t(reason)) : count);
  }
  return said;
}

const PART_WORD: Record<PartKind, Word> = {
  reliable: "hookPartReliable",
  effect: "hookPartEffect",
  fast: "hookPartFast",
  fits: "hookPartFits",
};

export const partNamed = (kind: PartKind, { t }: Words): string => t(PART_WORD[kind]);

const SIGNAL_WORD: Record<SignalKind, Word> = {
  secret: "hookSafeSecret",
  fetched: "hookSafeFetched",
  network: "hookSafeNetwork",
  credentials: "hookSafeCreds",
  "third-party": "agentHookFoundThirdParty",
};

export const signalSaid = ({ kind }: Signal, { t }: Words): string => t(SIGNAL_WORD[kind]);

const ADVICE_WORD: Record<Exclude<Advice, "narrow">, Word> = {
  verify: "hookDoVerify",
  faster: "hookDoFaster",
  deadline: "hookDoDeadline",
  reason: "hookDoReason",
  leave: "hookDoLeave",
};

export function adviceSaid({ advice, to }: ScorePart, words: Words): string | null {
  if (!advice) return null;
  if (advice !== "narrow") return words.t(ADVICE_WORD[advice]);
  return to ? words.fill("hookDoNarrow", toolsNamed(to, words)) : null;
}

export function gradeOf({ score }: Meter, version: string | null, { t, fill }: Words) {
  const graded = score?.versions.find((one) => one.version === version);
  if (!graded) return null;
  return graded.grade === null
    ? t("hookVersionNoGrade")
    : fill("hookScoreOf", String(graded.grade));
}

function effectSaid({ name, count = 0, share = 0 }: ScorePart, { event, words }: Measured): string {
  const on = name
    ? words.perCount("hookEffectOn", count, { name })
    : words.perCount(event === "stop" ? "hookEffectHandedBack" : "hookEffectStopped", count);
  return share >= LEAST_SHARE
    ? `${on} ${words.fill("hookEffectSpread", percent(words, share))}`
    : on;
}

function speedSaid({ meter, words }: Measured, whole: boolean): string | null {
  const { typicalMs, slowMs, timeoutSeconds } = timesOf(meter);
  if (typicalMs === null || slowMs === null) return null;
  const said = words.fill("hookFastSaid", seconds(words, typicalMs), seconds(words, slowMs));
  return whole && timeoutSeconds !== null
    ? `${said} ${words.fill("hookFastDeadline", String(timeoutSeconds))}`
    : said;
}

/** Why a part has its grade; `whole` also says the deadline. */
export function partSaid(part: ScorePart, of: Measured, whole = false): string | null {
  const { t, fill, perCount } = of.words;
  const { count = 0, name = "" } = part;
  switch (part.why) {
    case "all":
      return t(part.kind === "fits" ? "hookFitsAll" : "hookReliableAll");
    case "some":
      return perCount("hookReliableSome", count, { name: numbered(of.words, part.of ?? 0) });
    case "published":
      return perCount("hookReliablePublished", count);
    case "on":
      return effectSaid(part, of);
    case "spread":
      return fill("hookEffectSpread", percent(of.words, part.share ?? 0));
    case "never":
      return perCount("hookEffectNever", count);
    case "early":
      return t("hookEffectEarly");
    case "unseen":
      return t("hookEffectUnseen");
    case "said":
      return speedSaid(of, whole);
    case "narrow":
      return fill("hookFitsNarrow", toolsNamed(name, of.words));
    case "silent":
      return fill("hookFitsSilent", hookAgentNamed(name));
    case "unasked":
      return fill("hookFitsUnasked", hookAgentNamed(name));
    case "deaf":
      return perCount("hookFitsDeaf", count);
    case "mute":
      return perCount("hookFitsMute", count);
    case "speaks":
      return t("agentHookFoundSpeaks");
    case "beside":
      return t("agentHookFoundBeside");
    default:
      return null;
  }
}

export function weakestSaid(of: Measured): string | null {
  const { score } = of.meter;
  if (!score) return null;
  if (score.cap === "secret" || score.cap === "fetched") {
    const signal = score.signals?.find((one) => one.kind === score.cap);
    return signal ? signalSaid(signal, of.words) : null;
  }
  const weakest = weakestOf(score.parts);
  return weakest && partSaid(weakest, of);
}

export function waitSaid({ ran, score }: Meter, words: Words): string {
  if (ran < LITTLE_USE) return words.perCount("hookScoreLittle", ran);
  const none = words.t("hookScoreNone");
  const wait = score?.wait;
  if (!wait || wait.hours >= wait.ofHours) return none;
  const { hours, ofHours } = wait;
  return `${none} · ${words.fill("hookScoreWait", numbered(words, hours), numbered(words, ofHours))}`;
}

function lasted(words: Words, ms: number): string {
  if (ms < 60_000) return seconds(words, ms);
  const all = Math.round(ms / 1000);
  const [hours, minutes, rest] = [Math.floor(all / 3600), Math.floor((all % 3600) / 60), all % 60];
  const unit = (many: number, name: "hour" | "minute" | "second") =>
    new Intl.NumberFormat(words.locale, {
      style: "unit",
      unit: name,
      unitDisplay: "short",
    }).format(many);
  if (hours > 0)
    return minutes > 0 ? `${unit(hours, "hour")} ${unit(minutes, "minute")}` : unit(hours, "hour");
  return rest > 0 ? `${unit(minutes, "minute")} ${unit(rest, "second")}` : unit(minutes, "minute");
}

const dayAndMonth = ({ locale }: Words, iso: string): string =>
  new Intl.DateTimeFormat(locale, { day: "numeric", month: "short" }).format(new Date(iso));

const stoppedSaid = (count: number, { event, words }: Measured): string =>
  words.perCount(event === "stop" ? "hookFactHandedBack" : "hookFactStopped", count);

export function factsSaid(of: Measured): string[] {
  const { meter, words } = of;
  return [
    words.perCount("hookFactRan", meter.ran),
    ...(meter.acted > 0 ? [stoppedSaid(meter.acted, of)] : []),
    ...(meter.totalMs > 0 ? [words.fill("hookFactAdded", lasted(words, meter.totalMs))] : []),
    words.fill("hookFactSince", dayAndMonth(words, meter.firstAt)),
  ];
}

export const toolSaid = ({ name, ran, totalMs, acted }: Tool, of: Measured): string =>
  [
    name ?? of.words.t("hookMeterNoTool"),
    of.words.perCount("hookFactRan", ran),
    lasted(of.words, totalMs),
    ...(acted > 0 ? [stoppedSaid(acted, of)] : []),
  ].join(" · ");

export const restSaid = ({ tools, calls, totalMs }: Rest, words: Words): string =>
  words.perCount("hookMoreRest", tools, {
    name: `${words.perCount("hookFactRan", calls)}, ${lasted(words, totalMs)}`,
  });

export const slowSaid = (
  { tookMs, tool, at, acted }: Slow,
  { event, words }: Measured,
  now = new Date(),
): string =>
  [
    seconds(words, tookMs),
    tool ?? words.t("hookMeterNoTool"),
    stamped(words, at, now),
    ...(acted ? [words.t(event === "stop" ? "hookSlowHandedBack" : "hookSlowStopped")] : []),
  ].join(" · ");
