import type { PluginTone, TreeAdd, TreeRow } from "tisty-api";
import { below } from "../agentGroups";
import type { AgentRow } from "../agentsSync";
import type { Filed, Folded, Papers } from "../api/documents";
import { t } from "../locales";
import { mayAdd, type TreeShown } from "../plugins/trees";
import type { SkillGroup } from "./agentRows";

type TistyRow = Extract<TreeRow, { tisty: unknown }>["tisty"];

export interface LaidAdd {
  readonly title: string;
  readonly command: string;
  readonly choices: NonNullable<TreeAdd["choices"]>;
}

export type LaidRow =
  | {
      readonly is: "section";
      readonly id: string;
      readonly title: string;
      readonly add?: LaidAdd;
      readonly rows: readonly LaidRow[];
    }
  | { readonly is: "folder"; readonly folder: Folded; readonly rows: readonly LaidRow[] }
  | {
      readonly is: "name";
      readonly key: string;
      readonly name: string;
      readonly rows: readonly LaidRow[];
    }
  | { readonly is: "skill"; readonly skill: SkillGroup }
  | { readonly is: "doc"; readonly doc: Filed }
  | { readonly is: "tisty"; readonly which: TistyRow };

/** What a plugin says of a document beside its name, in the words of its manifest or, once unsure, in Tisty's. */
export interface DocSaid {
  readonly dot?: { readonly tone: PluginTone; readonly said: string };
  readonly note?: string;
}

export interface Laid {
  readonly rows: readonly LaidRow[];
  readonly said: ReadonlyMap<string, DocSaid>;
  /** Every document a row names, so it is not drawn again where it is kept. */
  readonly placed: ReadonlySet<string>;
  /** Those drawn away from their own folder, where nothing can be dropped beside them. */
  readonly apart: ReadonlySet<string>;
  /** Folders with a row of their own, or with every document drawn elsewhere. */
  readonly folders: ReadonlySet<string>;
}

const skillKey = (doc: Filed, row: AgentRow | undefined): string | undefined =>
  row?.skill ? `skill:${doc.folder ?? ""}:${row.level}:${row.skill}` : undefined;

function skillOver(
  name: string,
  rows: readonly LaidRow[],
  agentRows: ReadonlyMap<string, AgentRow>,
): SkillGroup | undefined {
  const docs = rows.flatMap((one) => (one.is === "doc" ? [one.doc] : []));
  const keys = new Set(docs.map((doc) => skillKey(doc, agentRows.get(doc.file))));
  const [key] = keys;
  return docs.length === rows.length && keys.size === 1 && key
    ? { key, label: name, docs }
    : undefined;
}

const holdsDocs = (row: LaidRow): boolean => row.is !== "tisty";

/** Turns what a plugin said into rows over the documents and folders drawn now. */
export function layRows(
  shown: TreeShown,
  { docs, folders }: Papers,
  agentRows: ReadonlyMap<string, AgentRow>,
  root: string,
): Laid {
  const { tree, unsure } = shown;
  const byFile = new Map(
    docs.filter((one) => !one.away && !one.pageOf).map((one) => [one.file, one]),
  );
  const byId = new Map(folders.filter((one) => !one.away).map((one) => [one.id, one]));
  const said = new Map<string, DocSaid>();
  const placed = new Set<string>();
  const apart = new Set<string>();
  const own = new Set<string>();
  const names = new Map<string, number>();
  const canAdd = mayAdd(shown);

  const add = (one: TreeAdd | undefined): LaidAdd | undefined => {
    const action = canAdd && one && tree.actions?.find((it) => it.id === one.action);
    return action
      ? { title: action.title, command: action.command, choices: one.choices ?? [] }
      : undefined;
  };

  const lay = (rows: readonly TreeRow[], folder: string): LaidRow[] =>
    rows.flatMap((row): LaidRow[] => {
      if (row.doc !== undefined) {
        const doc = byFile.get(row.doc);
        if (!doc || placed.has(doc.id)) return [];
        placed.add(doc.id);
        if (doc.folder !== folder) apart.add(doc.id);
        const state = tree.states?.find((one) => one.id === row.state);
        const note = tree.notes?.find((one) => one.id === row.note?.id)?.title;
        said.set(doc.id, {
          dot:
            state &&
            (unsure.has(doc.file)
              ? { tone: "off", said: t("pluginTreeUnsure") }
              : { tone: state.tone, said: state.title }),
          note: note?.replace("{name}", () => row.note?.name ?? ""),
        });
        return [{ is: "doc", doc }];
      }
      if (row.tisty !== undefined) return [{ is: "tisty", which: row.tisty }];
      if (row.folder !== undefined) {
        const at = byId.get(row.folder);
        if (!at || at.id === root || own.has(at.id)) return [];
        own.add(at.id);
        return [{ is: "folder", folder: at, rows: lay(row.rows, at.id) }];
      }
      const inside = lay(row.rows, folder);
      const full = inside.some(holdsDocs);
      if (row.name !== undefined) {
        const skill = skillOver(row.name, inside, agentRows);
        if (skill) return skill.docs.length === 1 ? inside : [{ is: "skill", skill }];
        if (!full) return [];
        const nth = (names.get(row.name) ?? 0) + 1;
        names.set(row.name, nth);
        return [{ is: "name", key: `name:${row.name}:${nth}`, name: row.name, rows: inside }];
      }
      const section = tree.sections?.find((one) => one.id === row.section);
      const plus = add(row.add);
      if (!section || (!full && !plus)) return [];
      return [
        {
          is: "section",
          id: section.id,
          title: section.title,
          add: plus,
          rows: full ? inside : [],
        },
      ];
    });

  const rows = lay(shown.rows, root);
  const under = below(folders, root);
  const drawn = new Set(own);
  for (const at of own) for (const one of below(folders, at)) drawn.add(one);
  const emptied = [...under].filter((id) => {
    if (id === root || drawn.has(id)) return false;
    const inside = below(folders, id);
    const held = docs.filter(
      (one) => !one.away && !one.pageOf && one.folder && inside.has(one.folder),
    );
    return (
      held.length > 0 && held.every((one) => placed.has(one.id) || drawn.has(one.folder ?? ""))
    );
  });
  return { rows, said, placed, apart, folders: new Set([...own, ...emptied]) };
}
