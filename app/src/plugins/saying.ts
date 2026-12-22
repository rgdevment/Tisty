import type { Lacks, Refusal } from "tisty-api";
import { fill, t } from "../locales";
import { plainly, saidForPeople } from "../refusal";
import { canOf } from "./keeping";

export interface Why {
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
  locked: "pluginSaidLocked",
  behind: "pluginSaidBehind",
  barred: "pluginSaidBarred",
  absent: "pluginSaidAbsent",
};

export function wordsOf(code: Refusal, lacks?: Lacks, why?: Why): string {
  if (why && saidForPeople(why)) return plainly(why);
  if (lacks?.by === "person")
    return fill(
      lacks.ask === "settings" ? "pluginSaidUngiven" : "pluginSaidUnasked",
      canOf(lacks.permission),
    );
  return t(SAID[code]);
}

export const nameless = (problem: unknown): Why | undefined => {
  const { code, name } = (problem ?? {}) as Partial<Why>;
  return typeof code === "string" && name === undefined ? { code } : undefined;
};
