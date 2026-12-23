import type { HTMLAttributes, ReactNode } from "react";
import type { AgentRow } from "../agentsSync";
import type { Filed, Folded } from "../api/documents";
import {
  AddMenu,
  AgentHeading,
  type RowOf,
  TistySection,
  type TistySeeing,
} from "./AgentGroupRows";
import type { Drawn, SkillGroup } from "./agentRows";
import { IdleSkills } from "./HomeSkills";
import SkillReaders from "./SkillReaders";
import SkillsShort from "./SkillsShort";
import TreeSection, { type Sections, sectionKey } from "./TreeSection";
import type { LaidAdd, LaidRow } from "./treeLaying";

export interface TreeDraw {
  step: number;
  rowOf: RowOf;
  sections: Sections;
  /// How Tisty reads each document of an agent, by file.
  rows: ReadonlyMap<string, AgentRow>;
  tisty: TistySeeing;
  paper: (doc: Filed, depth: number) => ReactNode;
  skill: (group: SkillGroup, depth: number) => ReactNode;
  branch: (folder: Folded, depth: number, rows: readonly LaidRow[]) => ReactNode;
  /// What makes a section take what is dropped on it, as its folder does.
  dropOf: (folder: string, section: string) => HTMLAttributes<HTMLDivElement>;
  onAdd: (add: LaidAdd, choice?: string) => void;
}

interface Props {
  rows: readonly LaidRow[];
  folder: string;
  /// What tells apart two sections of one name in one folder.
  scope?: string;
  depth: number;
  draw: TreeDraw;
}

const asDrawn = (row: LaidRow): Drawn[] => {
  if (row.is === "doc") return [{ doc: row.doc }];
  return row.is === "skill" ? [{ skill: row.skill }] : [];
};

function PlusOf({ add, at, draw }: Readonly<{ add: LaidAdd; at: string; draw: TreeDraw }>) {
  const { title, choices } = add;
  const only = choices.length === 1 ? choices[0].name : undefined;
  return (
    <AddMenu
      label={only ? `${title} · ${only}` : title}
      rowKey={`${at}:new`}
      rowOf={draw.rowOf}
      onAdd={() => draw.onAdd(add)}
      choices={choices.map(({ name, value }) => ({
        key: value,
        label: name,
        onPick: () => draw.onAdd(add, value),
      }))}
    />
  );
}

function Section({
  row,
  ...at
}: Readonly<Omit<Props, "rows"> & { row: Extract<LaidRow, { is: "section" }> }>) {
  const { folder, scope = folder, depth, draw } = at;
  // Tisty draws its own sections in the same folder for what the plugin left out.
  const id = sectionKey(scope, `plugin:${row.id}`);
  const inner = { folder, scope: `${scope}/${row.id}`, depth: depth + 1, draw };
  const narrows = row.rows.some((one) => one.is === "tisty" && one.which === "skills-unused");
  return (
    <TreeSection
      id={id}
      named={row.title}
      depth={depth}
      step={draw.step}
      rowOf={draw.rowOf}
      sections={draw.sections}
      drop={draw.dropOf(folder, id)}
      add={row.add && <PlusOf add={row.add} at={id} draw={draw} />}
    >
      {narrows ? (
        <IdleSkills
          drawn={row.rows.flatMap(asDrawn)}
          rows={draw.rows}
          rowKey={`${id}:idle`}
          rowOf={draw.rowOf}
          depth={depth + 1}
          step={draw.step}
        >
          {(idle) => (
            <PluginTreeRows
              {...inner}
              rows={idle ? row.rows.filter((one) => asDrawn(one).some((it) => idle(it))) : row.rows}
            />
          )}
        </IdleSkills>
      ) : (
        <PluginTreeRows {...inner} rows={row.rows} />
      )}
    </TreeSection>
  );
}

/// The rows a plugin put in a folder of Tisty's own, each drawn with the piece Tisty draws its own with.
export default function PluginTreeRows({
  rows,
  folder,
  scope = folder,
  depth,
  draw,
}: Readonly<Props>) {
  const { step } = draw;
  return rows.map((row) => {
    if (row.is === "doc") return draw.paper(row.doc, depth);
    if (row.is === "skill") return draw.skill(row.skill, depth);
    if (row.is === "folder") return draw.branch(row.folder, depth, row.rows);
    if (row.is === "section")
      return (
        <Section key={row.id} row={row} folder={folder} scope={scope} depth={depth} draw={draw} />
      );
    if (row.is === "name")
      return (
        <li key={row.key}>
          <ul>
            <AgentHeading named={row.name} depth={depth} step={step} />
            <PluginTreeRows
              rows={row.rows}
              folder={folder}
              scope={`${scope}/${row.key}`}
              depth={depth + 1}
              draw={draw}
            />
          </ul>
        </li>
      );
    if (row.which === "skill-readers")
      return <SkillReaders key={row.which} depth={depth} step={step} />;
    if (row.which === "skills-short")
      return <SkillsShort key={row.which} depth={depth} step={step} />;
    if (row.which === "tisty-own")
      return (
        <TistySection
          key={row.which}
          id={sectionKey(scope, "tisty")}
          depth={depth}
          step={step}
          rowOf={draw.rowOf}
          sections={draw.sections}
          {...draw.tisty}
        />
      );
    return null;
  });
}
