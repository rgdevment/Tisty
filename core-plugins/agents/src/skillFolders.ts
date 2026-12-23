import type { AgentRow } from "tisty-api";

const SKILL_FILE = "/skill.md";

export const skillsIn = (rows: readonly AgentRow[]): ReadonlyMap<string, string> => {
  const dirs = new Map<string, string[]>();
  for (const { level, name } of rows)
    if (name.toLowerCase().endsWith(SKILL_FILE))
      dirs.set(level, [...(dirs.get(level) ?? []), name.slice(0, -SKILL_FILE.length)]);
  for (const all of dirs.values()) all.sort((one, two) => one.length - two.length);
  return new Map(
    rows.map(({ id, level, name }) => [
      id,
      dirs.get(level)?.find((dir) => name.startsWith(`${dir}/`)) ?? name.split("/")[0],
    ]),
  );
};

export const heads = (row: AgentRow, skill: string): boolean =>
  row.name.toLowerCase() === `${skill}${SKILL_FILE}`.toLowerCase();
