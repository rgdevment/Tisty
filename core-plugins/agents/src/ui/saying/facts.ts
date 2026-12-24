import type { AgentDoc, AgentHere as Here, AgentPlace as Place } from "tisty-api";
import { addressOf } from "../../core/front.ts";
import type { Word, Words } from "../../words/index.ts";
import { weigh } from "../../words/weigh.ts";
import type { Told } from "../parts.ts";

type Sized = Pick<Told, "value" | "tone">;

const CODEX_CAP = 32 * 1024;
const CODEX_NEAR = 28 * 1024;
const ANTIGRAVITY_CAP = 24_000;

export function sizeOf({ kind }: AgentDoc, { agent, bytes }: Place, { fill }: Words): Sized | null {
  if (bytes === null) return null;
  const value = weigh(bytes);
  if (kind !== "rule") return { value };
  if (agent === "antigravity" && bytes > ANTIGRAVITY_CAP)
    return { value: fill("agentFileOverAntigravity", value), tone: "red" };
  if (agent !== "codex" || bytes < CODEX_NEAR) return { value };
  return bytes > CODEX_CAP
    ? { value: fill("agentFileOverCap", value), tone: "red" }
    : { value: fill("agentFileNearCap", value), tone: "amber" };
}

const endsOf = (flags: readonly string[], { t }: Words): string => {
  if (flags.includes("crlf")) return "CRLF";
  return flags.includes("as-is") ? t("agentFileMixedEnds") : "LF";
};

export function formatOf({ code }: AgentDoc, body: string, words: Words): string {
  const [address = "", ...flags] = addressOf(body);
  const ending = address.match(/\.([a-z0-9]+)$/i)?.[1]?.toUpperCase();
  return [
    code ? (ending ?? words.t("agentFilePlain")) : "Markdown",
    endsOf(flags, words),
    flags.includes("bom") && "BOM",
    flags.includes("open-end") && words.t("agentFileOpenEnd"),
  ]
    .filter(Boolean)
    .join(" · ");
}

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

function standsOf(doc: AgentDoc, { t, fill }: Words): string {
  if (doc.folderOff) return t("agentFileSyncsFolderOff");
  if (doc.here !== "applied" && doc.here !== "away") return t(NOT_HERE[doc.here]);
  if (doc.places.length === 0) return t("agentFileSyncsNowhere");
  if (doc.places.every((one) => one.state.kind === "no-consent"))
    return t("agentFileSyncsNotAllowed");
  const stopped = doc.places.filter((one) => ["off", "no-consent"].includes(one.state.kind));
  if (stopped.length === doc.places.length) return t("agentFileSyncsPaused");
  if (stopped.length > 0)
    return fill("agentFileSyncsBut", stopped.map((one) => one.name).join(", "));
  return t(doc.kind === "memory" ? "agentFileSyncsReads" : "agentFileSyncsYes");
}

export const syncsOf = (doc: AgentDoc, words: Words): string =>
  doc.proposal ? words.fill("agentFileSyncsProposal", standsOf(doc, words)) : standsOf(doc, words);

export function copiesSaid({ copies }: Place, { t, fill, perCount }: Words): string {
  if (copies.length === 0) return t("agentFileNone");
  const said = perCount("agentBackups", copies.length);
  return copies.some((one) => one.pinned) ? fill("agentCopiesWithOriginal", said) : said;
}

export function noteOf(doc: AgentDoc, place: Place, { t, fill }: Words): string | null {
  if (place.state.kind === "fronted") return t("agentFronted");
  if (doc.level === "global" && doc.kind === "rule" && place.agent === "copilot")
    return t("agentCopilotFiles");
  if (place.shared === 2) return t("agentComposedOne");
  return place.shared > 2 ? fill("agentComposed", String(place.shared - 1)) : null;
}

const SHARED_LEVELS = ["codex", "dsh"];

export function forWhom({ level, levelName }: AgentDoc, { t, fill }: Words): string {
  if (level === "global") return t("agentForAll");
  if (SHARED_LEVELS.includes(level)) return t("agentForShared");
  return fill("agentForOnly", levelName ?? level);
}
