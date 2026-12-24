import type { Lacks, Refusal } from "tisty-api";
import { fill, t } from "../locales";
import { plainly, saidForPeople } from "../refusal";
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

export function wordsOf(code: Refusal, lacks?: Lacks, reason?: Reason): string {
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
