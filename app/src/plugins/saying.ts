import type { Lacks, Refusal } from "tisty-api";
import { fill, t } from "../locales";
import { plainly, saidForPeople } from "../refusal";
import { canOf } from "./keeping";
import { NOTIFICATIONS } from "./lacking";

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
  closed: "pluginSaidClosed",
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
  locked: "pluginSaidLocked",
  malformed: "pluginSaidMalformed",
  unreadable: "pluginSaidUnreadable",
};

export function wordsOf(code: Refusal, lacks?: Lacks, reason?: Reason): string {
  if (reason && saidForPeople(reason)) return plainly(reason);
  if (lacks?.permission === NOTIFICATIONS)
    return t(lacks.by === "person" ? "pluginSaidSilenced" : "pluginSaidNoticesOff");
  if (lacks?.by === "person")
    return fill(
      lacks.ask === "settings" ? "pluginSaidUngiven" : "pluginSaidUnasked",
      canOf(lacks.permission),
    );
  return t(SAID[code]);
}

export const nameless = (problem: unknown): Reason | undefined => {
  const { code, name } = (problem ?? {}) as Partial<Reason>;
  return typeof code === "string" && name === undefined ? { code } : undefined;
};
