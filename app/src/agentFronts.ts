import type { FrontKey } from "tisty-editor/edit";
import { type AgentDoc, agentHead } from "./agentDocs";
import { numbered } from "./format";
import { fill, t } from "./locales";
import { type SkillHeader, type SkillSplit, skillSplit, withSkillHeader } from "./skillFront";
import type { SkillMeter } from "./skillMeter";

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

// The Agent Skills limits: past them an agent may cut the description or carry the whole body.
const ABOUT_MOST = 1024;
const BODY_MOST = 500;
const PERSON_ONLY = /^disable-model-invocation[ \t]*:[ \t]*["']?true["']?[ \t]*(?:#.*)?$/im;

const linesOf = (text: string): number =>
  text === "" ? 0 : text.replace(/\r?\n$/, "").split(/\r?\n/).length;

const folderOf = (doc: AgentDoc): string | null => {
  const parts = doc.name.split("/");
  return parts.length > 1 ? parts[0] : null;
};

// A skill the agent may not pick, or one used where Tisty cannot see who picked it, proves nothing.
export const neverChosen = (meter: SkillMeter, head: string): boolean =>
  meter.byPerson > 0 &&
  meter.byAgent === 0 &&
  meter.unseenIn.length === 0 &&
  !PERSON_ONLY.test(head);

// Only what is wrong is said; a broken or incomplete header is left to its own note.
export const skillChecks = (doc: AgentDoc, body: string, meter?: SkillMeter): string[] => {
  const split = skillOf(doc, body);
  if (!split || split.trouble !== null) return [];
  const said: string[] = [];
  const folder = folderOf(doc);
  if (folder && split.header.name !== folder) said.push(fill("skillHeadFolder", folder));
  const about = [...split.header.description].length;
  if (about > ABOUT_MOST) said.push(fill("skillCheckLong", numbered(about)));
  const lines = linesOf(split.body);
  if (lines > BODY_MOST) said.push(fill("skillCheckBody", numbered(lines)));
  if (meter && neverChosen(meter, split.head)) said.push(t("skillCheckNeverChosen"));
  return said;
};
