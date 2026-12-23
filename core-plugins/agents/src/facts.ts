import type { AgentDoc, AgentHere as Here, AgentPlace as Place } from "tisty-api";
import { addressOf } from "./front";
import { fill, perCount, t, type Word } from "./locales";
import { weigh } from "./weigh";

export type Tone = "amber" | "red";

export interface Sized {
  readonly value: string;
  readonly tone?: Tone;
}

export const touched = (place: Place): boolean =>
  ["outside", "both", "unproven"].includes(place.said.state);

const CODEX_CAP = 32 * 1024;
const CODEX_NEAR = 28 * 1024;
const ANTIGRAVITY_CAP = 24_000;

export const sizeOf = (doc: AgentDoc, place: Place): Sized | null => {
  if (place.bytes === null) return null;
  const value = weigh(place.bytes);
  if (doc.kind !== "rule") return { value };
  if (place.assistant === "antigravity" && place.bytes > ANTIGRAVITY_CAP)
    return { value: fill("agentFileOverAntigravity", value), tone: "red" };
  if (place.assistant !== "codex" || place.bytes < CODEX_NEAR) return { value };
  return place.bytes > CODEX_CAP
    ? { value: fill("agentFileOverCap", value), tone: "red" }
    : { value: fill("agentFileNearCap", value), tone: "amber" };
};

export const formatOf = (doc: AgentDoc, body: string): string => {
  const [address = "", ...flags] = addressOf(body);
  const ending = address.match(/\.([a-z0-9]+)$/i)?.[1]?.toUpperCase();
  const ends = flags.includes("crlf")
    ? "CRLF"
    : flags.includes("as-is")
      ? t("agentFileMixedEnds")
      : "LF";
  return [
    doc.code ? (ending ?? t("agentFilePlain")) : "Markdown",
    ends,
    flags.includes("bom") && "BOM",
    flags.includes("open-end") && t("agentFileOpenEnd"),
  ]
    .filter(Boolean)
    .join(" · ");
};

const NOT_HERE: Record<Exclude<Here, "applied" | "away">, Word> = {
  waiting: "agentFileSyncsWaiting",
  "approved-waiting": "agentFileSyncsWaiting",
  declined: "agentFileSyncsDeclined",
  "not-agreed": "agentFileSyncsNotAgreed",
  "placed-by-agent": "agentFileSyncsPlacedByAgent",
  "other-memory": "agentFileSyncsOtherMemory",
  "other-computer": "agentFileSyncsOtherComputer",
  apart: "agentFileSyncsApart",
  contested: "agentFileSyncsContested",
  aside: "agentFileSyncsAside",
  "hook-waiting": "agentHookWaiting",
  "hook-registered": "agentHookRegistered",
  newer: "agentFileSyncsNewer",
};

const standsOf = (doc: AgentDoc): string => {
  if (doc.folderOff) return t("agentFileSyncsFolderOff");
  if (doc.here !== "applied" && doc.here !== "away") return t(NOT_HERE[doc.here]);
  if (doc.places.length === 0) return t("agentFileSyncsNowhere");
  if (doc.places.every((one) => one.said.state === "no-consent"))
    return t("agentFileSyncsNotAllowed");
  const stopped = doc.places.filter((one) => ["off", "no-consent"].includes(one.said.state));
  if (stopped.length === doc.places.length) return t("agentFileSyncsPaused");
  if (stopped.length > 0)
    return fill("agentFileSyncsBut", stopped.map((one) => one.named).join(", "));
  return t(doc.kind === "memory" ? "agentFileSyncsReads" : "agentFileSyncsYes");
};

export const syncsOf = (doc: AgentDoc): string =>
  doc.proposal ? fill("agentFileSyncsProposal", standsOf(doc)) : standsOf(doc);

export const wroteOf = (places: readonly Place[]): string | null =>
  places
    .flatMap((one) => (one.changedAt ? [one.changedAt] : []))
    .sort((one, two) => Date.parse(two) - Date.parse(one))[0] ?? null;

export const backupsSaid = (place: Place): string => {
  if (place.kept.length === 0) return t("agentFileNone");
  const said = perCount("agentBackups", place.kept.length);
  return place.kept.some((one) => one.pinned) ? fill("agentCopiesWithOriginal", said) : said;
};

export const noteOf = (doc: AgentDoc, place: Place): string | null => {
  if (place.said.state === "fronted") return t("agentFronted");
  if (doc.level === "global" && doc.kind === "rule" && place.assistant === "copilot")
    return t("agentCopilotFiles");
  if (place.shared === 2) return t("agentComposedOne");
  return place.shared > 2 ? fill("agentComposed", String(place.shared - 1)) : null;
};

const SHARED_LEVELS = ["codex", "dsh"];

export const forWhom = (doc: AgentDoc): string => {
  if (doc.level === "global") return t("agentForAll");
  if (SHARED_LEVELS.includes(doc.level)) return t("agentForShared");
  return fill("agentForOnly", doc.named ?? doc.level);
};

export const readersOf = (places: readonly Place[]): string[] => [
  ...new Set(
    places
      .filter((one) => one.said.state !== "fronted")
      .flatMap((one) => (one.readers.length > 0 ? one.readers : [one.named])),
  ),
];
