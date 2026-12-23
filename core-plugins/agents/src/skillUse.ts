import type { SkillMeter } from "tisty-api";
import { lastSaid, numbered } from "./format";
import { fill, perCount, t } from "./locales";

const KEPT = "_-.:@";
const AT_MOST = 128;

const keyOf = (said: string): string =>
  [...said.trim().replace(/^\/+/, "")]
    .filter((one) => /[A-Za-z0-9]/.test(one) || KEPT.includes(one))
    .slice(0, AT_MOST)
    .join("")
    .toLowerCase();

export const meterFor = (all: readonly SkillMeter[], name: string): SkillMeter | undefined => {
  const wanted = keyOf(name);
  return wanted ? all.find((one) => keyOf(one.skill) === wanted) : undefined;
};

const bySaid = (meter: SkillMeter): string | null => {
  if (meter.byAgent > 0 && meter.byPerson > 0)
    return fill("skillUseBy", numbered(meter.byAgent), numbered(meter.byPerson));
  if (meter.byAgent > 0) return perCount("skillUseAgentOnly", meter.byAgent);
  return meter.byPerson > 0 ? perCount("skillUseYouOnly", meter.byPerson) : null;
};

export const usesSaid = (meter: SkillMeter, now = new Date()): string =>
  meter.uses === 0
    ? t("skillUseNone")
    : [
        perCount("skillUses", meter.uses),
        meter.lastAt && fill("skillUseLast", lastSaid(meter.lastAt, now)),
        bySaid(meter),
      ]
        .filter(Boolean)
        .join(" · ");

export const unseenSaid = (meter: SkillMeter): string | null =>
  meter.unseenIn.length === 0 ? null : fill("skillUseUnseen", meter.unseenIn.join(", "));

export const costSaid = (meter: SkillMeter): string =>
  fill("skillCostSaid", numbered(meter.alwaysTokens), numbered(meter.onUseTokens));
