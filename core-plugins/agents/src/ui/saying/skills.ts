import type { SkillMeter } from "tisty-api";
import type { Fault } from "../../core/skill-head.ts";
import { lastSaid, numbered } from "../../words/format.ts";
import type { Speech } from "../../words/index.ts";

function byWhom({ byAgent, byPerson }: SkillMeter, words: Speech): string | null {
  if (byAgent > 0 && byPerson > 0)
    return words.fill("skillUseBy", numbered(words, byAgent), numbered(words, byPerson));
  if (byAgent > 0) return words.perCount("skillUseAgentOnly", byAgent);
  return byPerson > 0 ? words.perCount("skillUseYouOnly", byPerson) : null;
}

export const usesSaid = (meter: SkillMeter, words: Speech, now = new Date()): string =>
  meter.uses === 0
    ? words.t("skillUseNone")
    : [
        words.perCount("skillUses", meter.uses),
        meter.lastAt && words.fill("skillUseLast", lastSaid(words, meter.lastAt, now)),
        byWhom(meter, words),
      ]
        .filter(Boolean)
        .join(" · ");

export const unseenSaid = ({ unseenIn }: SkillMeter, { fill }: Speech): string | null =>
  unseenIn.length === 0 ? null : fill("skillUseUnseen", unseenIn.join(", "));

export const costSaid = ({ alwaysTokens, onUseTokens }: SkillMeter, words: Speech): string =>
  words.fill("skillCostSaid", numbered(words, alwaysTokens), numbered(words, onUseTokens));

export function faultSaid(fault: Fault, words: Speech): string {
  switch (fault.kind) {
    case "folder":
      return words.fill("skillHeadFolder", fault.folder);
    case "long":
      return words.fill("skillCheckLong", numbered(words, fault.many));
    case "body":
      return words.fill("skillCheckBody", numbered(words, fault.many));
    case "never-chosen":
      return words.t("skillCheckNeverChosen");
  }
}
