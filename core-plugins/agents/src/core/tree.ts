import type {
  AgentRow,
  AgentsState,
  DocCard,
  FolderCard,
  HookListed,
  HookLook,
  HookMeter as Meter,
  TreeAdd,
  TreeRow,
} from "tisty-api";
import { ASSISTANTS, assistantNamed } from "./assistants.ts";
import { mends, missedBy, registrable, runsNowhere } from "./hook-rules.ts";
import { heads, skillsIn } from "./skill-folders.ts";

export type AgentHook = Extract<HookListed, { kind: "tisty" }>;

export interface SeenHook {
  readonly hook: AgentHook;
  readonly look: HookLook | null;
  readonly meter?: Meter;
}

export interface Seen {
  readonly state: AgentsState;
  readonly rows: readonly AgentRow[];
  readonly hooks: readonly SeenHook[];
  readonly folders: readonly FolderCard[];
  /** Those under AGENTS neither archived nor a page of another. */
  readonly docs: readonly DocCard[];
  /** This computer's folder, when Tisty says which one it is. */
  readonly home: string | null;
  readonly makes: Makes;
  /** What the group of the rules for every assistant is called. */
  readonly forAll: string;
}

export interface Makes {
  readonly rules: boolean;
  readonly skills: boolean;
  readonly hooks: boolean;
}

const MOST_ROWS = 500;
const MOST_BYTES = 64 * 1024;
const LONGEST_NAME = 100;
const ALL = "global";

const rank = (level: string): number => {
  if (level === ALL) return -1;
  const at = ASSISTANTS.findIndex(([id]) => id === level);
  return at < 0 ? ASSISTANTS.length : at;
};

const byRank = (one: string, two: string): number =>
  rank(one) - rank(two) || one.localeCompare(two);

const named = (level: string, forAll: string): string =>
  level === ALL ? forAll : assistantNamed(level);

const lined = (name: string): string =>
  [...name.replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]+/gu, " ").trim()]
    .slice(0, LONGEST_NAME)
    .join("")
    .trim();

const noteOf = (level: string) => {
  if (level === ALL) return { id: "all" };
  return level === "shared" ? { id: "shared" } : { id: "only", name: assistantNamed(level) };
};

const skillRows = (rows: readonly AgentRow[], docs: readonly DocCard[]): TreeRow[] => {
  const folders = new Map(docs.map((one) => [one.id, one.folder]));
  const skills = skillsIn(rows);
  const groups = new Map<string, { name: string; docs: AgentRow[] }>();
  for (const row of rows) {
    const skill = skills.get(row.id) ?? row.name;
    const key = `${folders.get(row.id) ?? ""}:${row.level}:${skill}`;
    const last = skill.split("/").pop() ?? skill;
    const group = groups.get(key) ?? { name: last, docs: [] };
    if (heads(row, skill)) {
      group.docs.unshift(row);
      group.name = row.label === row.skill ? last : row.label;
    } else group.docs.push(row);
    groups.set(key, group);
  }
  return [...groups.values()].map(({ name, docs }): TreeRow => {
    if (docs.length === 1) return { kind: "doc", id: docs[0].id, note: noteOf(docs[0].level) };
    return {
      kind: "group",
      name: lined(name),
      rows: docs.map((row) => ({ kind: "doc", id: row.id })),
    };
  });
};

const ruleRows = (rows: readonly AgentRow[], forAll: string): TreeRow[] => {
  const levels = [...new Set(rows.map((one) => one.level))].sort(byRank);
  return levels.map((level) => ({
    kind: "group" as const,
    name: lined(named(level, forAll)),
    rows: rows.filter((one) => one.level === level).map((one) => ({ kind: "doc", id: one.id })),
  }));
};

// Cursor keeps its rules in its own settings, so it has no rules file to write.
const RULELESS = ["cursor"];

const ruleChoices = ({ state, forAll }: Seen, rules: readonly AgentRow[]) => {
  const paused = state.agents.filter((one) => !one.on).map((one) => one.id);
  const found = state.agents.map((one) => one.id).filter((one) => !RULELESS.includes(one));
  const levels = [...new Set([ALL, ...found, ...rules.map((one) => one.level)])]
    .filter((one) => !paused.includes(one))
    .sort(byRank);
  return levels.map((level) => ({ name: lined(named(level, forAll)), value: level }));
};

export const hookState = ({ hook, look, meter }: SeenHook): string => {
  if (!registrable(hook.state)) return "hook-off";
  if (!look) return "hook-failed";
  if (!look.doorOpen) return "hook-off";
  const seats = [look, ...look.distros];
  if (mends(look) || seats.some((one) => one.state === "changed" && !one.kept))
    return "hook-failed";
  if (seats.some((one) => one.state !== "registered")) return "hook-waits";
  if (look.distros.length === 0 && runsNowhere(look)) return "hook-off";
  if (!runsNowhere(look) && missedBy(look).length > 0) return "hook-failed";
  return meter?.warning ? "hook-warns" : "hook-on";
};

const weight = (rows: readonly TreeRow[]): number =>
  new TextEncoder().encode(JSON.stringify(rows)).length;

const cut = (rows: readonly TreeRow[], left: { rows: number }): TreeRow[] => {
  const kept: TreeRow[] = [];
  for (const row of rows) {
    if (left.rows === 0) break;
    left.rows -= 1;
    kept.push(row.rows ? { ...row, rows: cut(row.rows, left) } : row);
  }
  return kept;
};

/** As many rows as Tisty takes at once: it draws the documents left out after them. */
export const fitting = (rows: readonly TreeRow[], most = MOST_ROWS): TreeRow[] => {
  const kept = cut(rows, { rows: most });
  return most <= 1 || weight(kept) <= MOST_BYTES ? kept : fitting(rows, Math.floor(most / 2));
};

const section = (id: string, rows: readonly TreeRow[], add?: TreeAdd): TreeRow[] =>
  rows.length > 0 || add ? [{ kind: "section", id, ...(add && { add }), rows }] : [];

const everyones = (seen: Seen): TreeRow[] => {
  const { rows, docs, hooks, makes, forAll } = seen;
  const shared = rows.filter((one) => one.everyone);
  const skills = shared.filter((one) => one.kind === "skill");
  const rules = shared.filter((one) => one.kind === "rule");
  const here = hooks.filter((one) => one.hook.state !== "elsewhere");
  const readers: TreeRow[] = [
    { kind: "tisty", row: "skill-readers" },
    { kind: "tisty", row: "skills-short" },
  ];
  return [
    ...section(
      "skills",
      skills.length > 0 ? [...skillRows(skills, docs), ...readers] : [],
      makes.skills ? { action: "skill-new" } : undefined,
    ),
    ...section(
      "rules",
      ruleRows(rules, forAll),
      makes.rules ? { action: "rule-new", choices: ruleChoices(seen, rules) } : undefined,
    ),
    ...section(
      "hooks",
      here.map((one) => ({ kind: "doc", id: one.hook.id, state: hookState(one) })),
      makes.hooks ? { action: "hook-new" } : undefined,
    ),
    { kind: "tisty", row: "tisty-own" },
  ];
};

const insideOf = (folders: readonly FolderCard[], top: string): ReadonlySet<string> => {
  const inside = new Set([top]);
  for (let before = 0; before !== inside.size; ) {
    before = inside.size;
    for (const one of folders) if (one.parent && inside.has(one.parent)) inside.add(one.id);
  }
  return inside;
};

const homes = ({ rows, folders, docs: all, home, makes }: Seen): TreeRow[] => {
  if (!home) return [];
  const under = insideOf(folders, home);
  const mineDocs = all.filter((one) => one.folder && under.has(one.folder));
  const own = new Map(rows.map((one) => [one.id, one]));
  const isSkill = (one: DocCard) => own.get(one.id)?.kind === "skill";
  const held = new Set(mineDocs.map((one) => one.id));
  const skills = rows.filter((one) => one.kind === "skill" && held.has(one.id));
  const kids = folders.filter((one) => {
    if (one.parent !== home) return false;
    const inside = insideOf(folders, one.id);
    const docs = mineDocs.filter((doc) => doc.folder && inside.has(doc.folder));
    return docs.length === 0 || !docs.every(isSkill);
  });
  const loose = mineDocs.filter(
    (one) => one.folder === home && !isSkill(one) && own.get(one.id)?.kind !== "hook",
  );
  const rest: TreeRow[] = [
    ...kids.map((one) => ({ kind: "folder" as const, id: one.id, rows: [] })),
    ...(kids.length > 0 ? loose.map((one) => ({ kind: "doc" as const, id: one.id })) : []),
  ];
  const mine: TreeRow[] = [
    ...section(
      "skills",
      skills.length > 0 ? [{ kind: "tisty", row: "skills-unused" }, ...skillRows(skills, all)] : [],
      makes.skills ? { action: "skill-new-here" } : undefined,
    ),
    ...section("rules-memory", rest),
  ];
  return mine.length > 0 ? [{ kind: "folder", id: home, rows: mine }] : [];
};

const GLOBAL_FOLDER = "Global";

/** What Tisty draws inside AGENTS; whatever no row names goes after them, as Tisty would draw it. */
export const treeOf = (seen: Seen): TreeRow[] => {
  const root = seen.state.folder;
  const global = seen.folders.find((one) => one.parent === root && one.name === GLOBAL_FOLDER);
  const shared = everyones(seen);
  const first: TreeRow[] = global ? [{ kind: "folder", id: global.id, rows: shared }] : shared;
  return fitting([...first, ...homes(seen)]);
};
