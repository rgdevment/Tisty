import type { FrontKey } from "tisty-editor/edit";
import { type AgentDoc, agentHead } from "./agentDocs";
import { t } from "./locales";
import { type SkillHeader, type SkillSplit, skillSplit, withSkillHeader } from "./skillFront";

const SKILL_FILE = /(^|\/)SKILL\.md$/i;
const NEEDED = ["name", "description"] as const;

export const skillFile = (doc: AgentDoc): boolean =>
  doc.kind === "skill" && SKILL_FILE.test(doc.name);

const cursorRule = (doc: AgentDoc): boolean =>
  doc.kind === "rule" && doc.places.some((one) => one.at.toLowerCase().endsWith(".mdc"));

export const frontsFor = (doc: AgentDoc): readonly FrontKey[] => {
  if (skillFile(doc))
    return [
      { key: "name", hint: t("agentFrontName") },
      { key: "description", hint: t("agentFrontAbout") },
    ];
  if (cursorRule(doc))
    return [
      { key: "description", hint: t("agentFrontRuleAbout") },
      { key: "globs", hint: t("agentFrontGlobs") },
      { key: "alwaysApply", hint: t("agentFrontAlways") },
    ];
  return [];
};

export const skillOf = (doc: AgentDoc, body: string): SkillSplit | null =>
  skillFile(doc) ? skillSplit(body.slice(agentHead(body).length)) : null;

export const keptApart = (doc: AgentDoc | null, body: string): string => {
  const card = agentHead(body);
  const head = (doc && skillOf(doc, body)?.head) ?? "";
  return head.endsWith("\n") ? card + head : card;
};

export const withHeaderIn = (body: string, header: SkillHeader): string => {
  const card = agentHead(body);
  return card + withSkillHeader(body.slice(card.length), header);
};

export const skillLacks = (doc: AgentDoc, body: string): string[] => {
  const split = skillOf(doc, body);
  if (!split || split.trouble === "unread" || split.trouble === null) return [];
  return NEEDED.filter((key) => split.header[key].trim() === "");
};
