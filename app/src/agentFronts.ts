import type { FrontKey } from "tisty-editor/edit";
import { fields } from "tisty-editor/read";
import { type AgentDoc, agentHead } from "./agentDocs";
import { t } from "./locales";

const SKILL_FILE = /(^|\/)SKILL\.md$/i;
const NEEDED = ["name", "description"] as const;

const skillFile = (doc: AgentDoc): boolean => doc.kind === "skill" && SKILL_FILE.test(doc.name);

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

export const skillLacks = (doc: AgentDoc, body: string): string[] => {
  if (!skillFile(doc)) return [];
  const own = fields(body.slice(agentHead(body).length));
  return NEEDED.filter(
    (key) =>
      !own.some(
        (one) => one.key.toLowerCase() === key && one.values.some((value) => value.trim() !== ""),
      ),
  );
};
