import { describe, expect, it } from "vitest";
import { type AgentDoc, agentHead } from "../agentDocs";
import { frontsFor, skillLacks } from "../agentFronts";

const doc = (more: Partial<AgentDoc> = {}, at = "/home/me/.claude/CLAUDE.md"): AgentDoc =>
  ({
    kind: "rule",
    level: "claude",
    named: "Claude",
    name: "CLAUDE.md",
    label: "CLAUDE.md",
    places: [{ at }],
    ...more,
  }) as unknown as AgentDoc;

const skill = (name = "pr/SKILL.md") =>
  doc({ kind: "skill", name }, "/home/me/.claude/skills/pr/SKILL.md");

const CARD = "---\nagent: claude/rule/CLAUDE.md\n---\n";
const SKILL_CARD = "---\nagent: global/skill/pr/SKILL.md\n---\n";

describe("the Tisty block at the head of an agent document", () => {
  it("is the first front block with its last line break", () => {
    expect(agentHead(`${CARD}# Rules\n`)).toBe(CARD);
  });

  it("is nothing for a document that is not an agent's", () => {
    expect(agentHead("---\ntitle: x\n---\nBody\n")).toBe("");
    expect(agentHead("# Rules\n")).toBe("");
    expect(agentHead("")).toBe("");
  });

  it("keeps a BOM in the block", () => {
    expect(agentHead(`﻿${CARD}Body`)).toBe(`﻿${CARD}`);
  });

  it("is the whole text when the block has no line break after it", () => {
    const only = "---\nagent: claude/rule/CLAUDE.md\n---";
    expect(agentHead(only)).toBe(only);
  });

  it("stops at the first block when the file's own block follows", () => {
    const rest = "---\nname: pr\n---\nBody\n";
    expect(agentHead(`${SKILL_CARD}${rest}`)).toBe(SKILL_CARD);
  });
});

describe("the keys an agent document is offered", () => {
  it("offers name and description to a skill file, with a hint each", () => {
    const fronts = frontsFor(skill());
    expect(fronts.map((one) => one.key)).toEqual(["name", "description"]);
    expect(fronts.every((one) => one.hint.length > 0)).toBe(true);
  });

  it("offers them to a skill whose file is named in lower case or sits at the root", () => {
    expect(frontsFor(skill("skill.md")).map((one) => one.key)).toEqual(["name", "description"]);
  });

  it("offers nothing to a file of a skill that is not its SKILL.md", () => {
    expect(frontsFor(skill("pr/scripts/a.py"))).toEqual([]);
  });

  it("offers description, globs and alwaysApply to a rule with an mdc copy", () => {
    const rule = doc({}, "/home/me/.cursor/rules/style.MDC");
    expect(frontsFor(rule).map((one) => one.key)).toEqual(["description", "globs", "alwaysApply"]);
  });

  it("offers nothing to any other document", () => {
    expect(frontsFor(doc())).toEqual([]);
    expect(frontsFor(doc({ kind: "memory" }))).toEqual([]);
  });
});

describe("what a skill lacks in its own header", () => {
  const lacking = (body: string, one: AgentDoc = skill()) => skillLacks(one, body);

  it("lists both when the file has no header of its own", () => {
    expect(lacking(`${SKILL_CARD}Do it.\n`)).toEqual(["name", "description"]);
  });

  it("lists what is missing after the Tisty block", () => {
    expect(lacking(`${SKILL_CARD}---\nname: pr\n---\nDo it.\n`)).toEqual(["description"]);
    expect(lacking(`${SKILL_CARD}---\ndescription: Opens PRs\n---\nDo it.\n`)).toEqual(["name"]);
  });

  it("lists nothing when both are written", () => {
    expect(lacking(`${SKILL_CARD}---\nname: pr\ndescription: Opens PRs\n---\n`)).toEqual([]);
  });

  it("counts an empty value as missing", () => {
    expect(lacking(`${SKILL_CARD}---\nname:\ndescription: "  "\n---\n`)).toEqual([
      "name",
      "description",
    ]);
  });

  it("counts a folded description as present", () => {
    const body = `${SKILL_CARD}---\nname: pr\ndescription: >\n  Opens PRs\n  and more\n---\n`;
    expect(lacking(body)).toEqual([]);
  });

  it("does not take the Tisty block's keys for the file's own", () => {
    expect(lacking(`${SKILL_CARD}Do it.\n`)).toContain("name");
  });

  it("lists nothing for a document that is not a SKILL.md", () => {
    expect(lacking(`${CARD}Rules.\n`, doc())).toEqual([]);
    expect(lacking(`${SKILL_CARD}x\n`, skill("pr/scripts/a.py"))).toEqual([]);
  });
});
