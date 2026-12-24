import type { Lacks, Refusal } from "tisty-api";
import { fill, t } from "../locales";
import { plainly, saidForPeople, saidPlainly } from "../refusal";
import { canOf } from "./keeping";
import { GESTURE, HOSTS, silenced } from "./lacking";

export interface Reason {
  readonly code: string;
  readonly name?: string;
}

const SAID: Readonly<Record<Refusal, Parameters<typeof t>[0]>> = {
  unknown: "pluginSaidUnknown",
  denied: "pluginSaidDenied",
  invalid: "pluginSaidInvalid",
  timeout: "pluginSaidTimeout",
  busy: "pluginSaidBusy",
  full: "pluginSaidFull",
  "agents-off": "pluginSaidAgentsOff",
  failed: "pluginSaidFailed",
  stopped: "pluginSaidStopped",
  unapproved: "pluginSaidUnapproved",
  missing: "pluginSaidMissing",
  "too-big": "pluginSaidTooBig",
  unfit: "pluginSaidUnfit",
  changed: "pluginSaidChanged",
  behind: "pluginSaidBehind",
  barred: "pluginSaidBarred",
  absent: "pluginSaidAbsent",
  "not-running": "pluginSaidNotRunning",
  locked: "pluginSaidLocked",
  malformed: "pluginSaidMalformed",
  unreadable: "pluginSaidUnreadable",
};

// Tisty saves again by itself what its own editor holds, and nothing of a plugin.
const isHeldOpen = (problem: unknown): boolean =>
  (problem as Partial<Reason> | undefined)?.code === "documentHeldOpen";

/** Why Tisty could not write what a plugin sent, for the person. */
export const notWritten = (problem: unknown): string => {
  const said = saidPlainly(problem);
  return isHeldOpen(problem) ? t("pluginSaidHeld") : said;
};

export function wordsOf(code: Refusal, lacks?: Lacks, reason?: Reason): string {
  if (isHeldOpen(reason)) return t("pluginSaidHeld");
  if (reason && saidForPeople(reason)) return plainly(reason);
  if (lacks && silenced(lacks))
    return t(lacks.by === "person" ? "pluginSaidSilenced" : "pluginSaidNoticesOff");
  if (lacks?.permission === HOSTS) return t("pluginSaidHosts");
  if (lacks?.permission === GESTURE) return t("pluginSaidGesture");
  if (lacks?.by === "person")
    return fill(
      lacks.ask === "settings" ? "pluginSaidUngiven" : "pluginSaidUnasked",
      canOf(lacks.permission),
    );
  return t(SAID[code]);
}

/** What the person reads of a command that failed: why, when it was for a refusal of Tisty's, in Tisty's own words. */
export const notDone = (plugin: string, problem: unknown): string => {
  const { said } = (problem ?? {}) as { readonly said?: string };
  if (!said || said === t(SAID.failed)) return fill("pluginNoAnswer", plugin);
  return fill("pluginNotDone", plugin, said);
};

export const nameless = (problem: unknown): Reason | undefined => {
  const { code, name } = (problem ?? {}) as Partial<Reason>;
  return typeof code === "string" && name === undefined ? { code } : undefined;
};
