import type { ReactNode } from "react";
import { below } from "../agentGroups";
import type { AgentRow } from "../agentsSync";
import type { Filed, Folded, Papers } from "../core";
import { t } from "../locales";
import { AddButton, type RowOf } from "./AgentGroupRows";
import { grouped, type SkillGroup } from "./agentRows";
import TreeSection, { type Sections, sectionKey } from "./TreeSection";

export interface HomeDraw {
  step: number;
  papers: Papers;
  rows: ReadonlyMap<string, AgentRow>;
  rowOf: RowOf;
  paper: (doc: Filed, depth: number) => ReactNode;
  skill: (group: SkillGroup, depth: number) => ReactNode;
  onNewSkill?: (here: boolean) => void;
  sections: Sections;
}

interface Props extends HomeDraw {
  top: string;
  depth: number;
  folders: boolean;
  rest: ReactNode;
}

export const isHome = (folder: Folded): boolean => !!folder.agents?.computer && folder.agents.mine;

export const rowTone = (folder: Folded, faint: boolean): string =>
  `relative${faint ? " text-faint" : ""}${isHome(folder) ? " mt-2 border-t border-hair pt-2" : ""}`;

export const outsideSkills = (
  folder: Folded,
  papers: Filed[],
  rows: ReadonlyMap<string, AgentRow>,
): Filed[] =>
  folder.agents?.mine ? papers.filter((one) => rows.get(one.file)?.kind !== "skill") : papers;

export const skillsUnder = (
  papers: Papers,
  rows: ReadonlyMap<string, AgentRow>,
  top: string,
): Filed[] => {
  const tree = below(papers.folders, top);
  return papers.docs.filter(
    (one) =>
      !one.pageOf &&
      !one.away &&
      !!one.folder &&
      tree.has(one.folder) &&
      rows.get(one.file)?.kind === "skill",
  );
};

export default function HomeSkills({
  top,
  depth,
  step,
  papers,
  rows,
  folders,
  rest,
  rowOf,
  paper,
  skill,
  onNewSkill,
  sections,
}: Readonly<Props>) {
  const drawn = grouped(skillsUnder(papers, rows, top), rows);
  const section = { depth, step, rowOf, sections };
  return (
    <>
      {(drawn.length > 0 || !!onNewSkill) && (
        <TreeSection
          id={sectionKey(top, "skills")}
          label="agentGroupSkills"
          {...section}
          add={
            onNewSkill && (
              <AddButton
                label={t("skillNew")}
                rowKey={`skills:new:${top}`}
                rowOf={rowOf}
                onAdd={() => onNewSkill(true)}
              />
            )
          }
        >
          {drawn.map((one) =>
            "doc" in one ? paper(one.doc, depth + 1) : skill(one.skill, depth + 1),
          )}
        </TreeSection>
      )}
      {folders ? (
        <TreeSection
          id={sectionKey(top, "rules-memory")}
          label="agentGroupRulesMemory"
          {...section}
        >
          {rest}
        </TreeSection>
      ) : (
        rest
      )}
    </>
  );
}
