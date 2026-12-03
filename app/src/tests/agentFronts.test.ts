import { describe, expect, it } from "vitest";
import { type AgentDoc, agentHead } from "../agentDocs";
import { frontsFor, keptApart, skillLacks, skillOf, withHeaderIn } from "../agentFronts";
import { skillSplit } from "../skillFront";
import { withTrigger } from "../userHooks";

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

  it("does not cap a long description", () => {
    const long = "word ".repeat(200).trim();
    expect(lacking(`${SKILL_CARD}---\nname: pr\ndescription: ${long}\n---\n`)).toEqual([]);
    const header = `---\nname: pr\ndescription: Opens PRs\nnotes: ${"x".repeat(5000)}\n---\n`;
    expect(lacking(`${SKILL_CARD}${header}`)).toEqual([]);
  });

  it("lists nothing for a header YAML would not read, which the card offers to repair", () => {
    expect(lacking(`${SKILL_CARD}---\nname: pr\ndescription: a: b\n---\nDo it.\n`)).toEqual([]);
  });

  it("lists both for a header that never closes", () => {
    expect(lacking(`${SKILL_CARD}---\nname: pr\nDo it.\n`)).toEqual(["name", "description"]);
  });

  it("does not take the Tisty block's keys for the file's own", () => {
    expect(lacking(`${SKILL_CARD}Do it.\n`)).toContain("name");
  });

  it("lists nothing for a document that is not a SKILL.md", () => {
    expect(lacking(`${CARD}Rules.\n`, doc())).toEqual([]);
    expect(lacking(`${SKILL_CARD}x\n`, skill("pr/scripts/a.py"))).toEqual([]);
  });
});

const SKILL_HEAD = "---\nname: pr\ndescription: Opens PRs\nlicense: MIT\n---\n";
const HOOK_CARD =
  "---\nagent: global/hook/lint.sh\nhook-event: before-tool\nhook-tools: any\n---\n";

describe("what is kept out of the editor of an agent document", () => {
  const hook = () => doc({ kind: "hook", name: "lint.sh" }, "/home/me/.claude/hooks/lint.sh");

  it("is the Tisty block and the skill's own header for a sound SKILL.md", () => {
    const body = `${SKILL_CARD}${SKILL_HEAD}Do it.\n`;
    expect(keptApart(skill(), body)).toBe(`${SKILL_CARD}${SKILL_HEAD}`);
    expect(body.slice(keptApart(skill(), body).length)).toBe("Do it.\n");
  });

  it("is the Tisty block alone when the skill's header is not sound", () => {
    for (const rest of [
      "Do it.\n",
      "---\nname: pr\ndescription: a: b\n---\nDo it.\n",
      "---\nname: pr\n---\nDo it.\n",
      "---\nname: pr\nDo it.\n",
    ])
      expect(keptApart(skill(), `${SKILL_CARD}${rest}`), rest).toBe(SKILL_CARD);
  });

  it("is the Tisty block alone when the header has no line break after it", () => {
    expect(keptApart(skill(), `${SKILL_CARD}---\nname: pr\ndescription: x\n---`)).toBe(SKILL_CARD);
  });

  it("leaves a skill's other files and a skill file with no Tisty block as they are", () => {
    const body = `${SKILL_CARD}${SKILL_HEAD}Do it.\n`;
    expect(keptApart(skill("pr/scripts/a.py"), body)).toBe(SKILL_CARD);
    expect(keptApart(skill(), SKILL_HEAD)).toBe(SKILL_HEAD);
  });

  it("is only the Tisty block for a rule, and nothing without a document", () => {
    const body = `${CARD}---\nname: pr\ndescription: x\n---\nRules.\n`;
    expect(keptApart(doc(), body)).toBe(CARD);
    expect(keptApart(null, body)).toBe(CARD);
    expect(keptApart(null, "# Rules\n")).toBe("");
  });

  it("keeps a hook's own lines out of the editor, as the Tisty block does", () => {
    const body = `${HOOK_CARD}echo hi\n`;
    expect(keptApart(hook(), body)).toBe(agentHead(body));
    expect(keptApart(hook(), body)).toBe(HOOK_CARD);
  });

  it("keeps a hook's script when its moment changes", () => {
    const body = `${HOOK_CARD}echo hi\n`;
    const changed = withTrigger(body, {
      event: "after-tool",
      tools: "any",
      timeout: 30,
      agents: ["claude"],
    });
    expect(changed).not.toBe(body);
    expect(changed.slice(keptApart(hook(), changed).length)).toBe("echo hi\n");
    expect(agentHead(changed)).toContain("hook-event: after-tool");
  });
});

describe("a skill's header read from a whole agent document", () => {
  it("is the split of what follows the Tisty block", () => {
    const body = `${SKILL_CARD}${SKILL_HEAD}Do it.\n`;
    expect(skillOf(skill(), body)).toEqual(skillSplit(`${SKILL_HEAD}Do it.\n`));
    expect(skillOf(skill(), body)?.header).toEqual({ name: "pr", description: "Opens PRs" });
  });

  it("is nothing for a document that is not a SKILL.md", () => {
    expect(skillOf(doc(), `${CARD}${SKILL_HEAD}`)).toBeNull();
    expect(skillOf(skill("pr/scripts/a.py"), `${SKILL_CARD}${SKILL_HEAD}`)).toBeNull();
  });
});

describe("writing a skill's header back into an agent document", () => {
  it("changes name and description and leaves the Tisty block, other lines and words alone", () => {
    const body = `${SKILL_CARD}${SKILL_HEAD}Do it.\n`;
    const made = withHeaderIn(body, { name: "ship", description: "Ships it: now" });
    expect(made).toBe(
      `${SKILL_CARD}---\nname: ship\ndescription: 'Ships it: now'\nlicense: MIT\n---\nDo it.\n`,
    );
  });

  it("is the same text when the header does not change", () => {
    const body = `${SKILL_CARD}${SKILL_HEAD}Do it.\n`;
    expect(withHeaderIn(body, { name: "pr", description: "Opens PRs" })).toBe(body);
  });

  it("puts a header after the Tisty block when the file has none, keeping the words", () => {
    const body = `${SKILL_CARD}Do it.\n`;
    expect(withHeaderIn(body, { name: "pr", description: "Opens PRs" })).toBe(
      `${SKILL_CARD}---\nname: pr\ndescription: Opens PRs\n---\nDo it.\n`,
    );
  });

  it("repairs an unread header by keeping every old line after the new one", () => {
    const old = "---\nname: pr\ndescription: a: b\n---\nDo it.\n";
    expect(withHeaderIn(`${SKILL_CARD}${old}`, { name: "pr", description: "Opens PRs" })).toBe(
      `${SKILL_CARD}---\nname: pr\ndescription: Opens PRs\n---\n${old}`,
    );
  });

  it("works on a body with no Tisty block", () => {
    expect(withHeaderIn("Do it.\n", { name: "pr", description: "Opens PRs" })).toBe(
      "---\nname: pr\ndescription: Opens PRs\n---\nDo it.\n",
    );
  });
});
