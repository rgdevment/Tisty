import type { Row, Shelved } from "../api/pluginKeeping";
import { folded } from "../folding";
import { locale, t, type Word } from "../locales";
import { OFFICIAL_WHY } from "../officialWords";

export const CATEGORY_WORD = {
  developers: "pluginCategoryDevelopers",
  writing: "pluginCategoryWriting",
  planning: "pluginCategoryPlanning",
  visuals: "pluginCategoryVisuals",
  agents: "pluginCategoryAgents",
  integrations: "pluginCategoryIntegrations",
  personal: "pluginCategoryPersonal",
  appearance: "pluginCategoryAppearance",
} as const satisfies Record<string, Word>;

export type Category = keyof typeof CATEGORY_WORD;
export type Order = "name" | "recent";

export interface Sought {
  readonly asked: string;
  readonly category: Category | null;
  readonly order: Order;
}

export const NOTHING_SOUGHT: Sought = { asked: "", category: null, order: "name" };

interface Filed {
  readonly name: string;
  readonly categories?: readonly string[];
}

const known = (said: readonly string[] = []): Category[] =>
  said.filter((one): one is Category => Object.keys(CATEGORY_WORD).includes(one));

/** The categories that hold something, in the order Tisty lists them, with how many. */
export const filedUnder = (all: readonly Filed[]): [Category, number][] =>
  (Object.keys(CATEGORY_WORD) as Category[])
    .map((one): [Category, number] => [
      one,
      all.filter((filed) => filed.categories?.includes(one)).length,
    ])
    .filter(([, many]) => many > 0);

const byName = (one: Filed, other: Filed) => one.name.localeCompare(other.name, locale());

// Searched here, on what this computer already keeps: nothing of what the person types leaves it.
const answering = <One extends Filed>(
  all: readonly One[],
  { asked, category }: Sought,
  said: (one: One) => readonly (string | null | undefined)[],
): One[] => {
  const words = folded(asked).split(/\s+/).filter(Boolean);
  const has = (text: string) => words.every((word) => folded(text).includes(word));
  const found = all.filter(
    (one) =>
      (category === null || one.categories?.includes(category)) &&
      has(
        [one.name, ...known(one.categories).map((of) => t(CATEGORY_WORD[of])), ...said(one)].join(
          " ",
        ),
      ),
  );
  if (words.length === 0) return found;
  const named = found.filter((one) => has(one.name));
  return [...named, ...found.filter((one) => !named.includes(one))];
};

export const shelvedFor = (entries: readonly Shelved[], sought: Sought): Shelved[] => {
  const recent = (one: Shelved, other: Shelved) => (other.on ?? "").localeCompare(one.on ?? "");
  const ordered = [...entries].sort(
    (one, other) => (sought.order === "recent" && recent(one, other)) || byName(one, other),
  );
  return answering(ordered, sought, (one) => [
    ...one.keywords,
    one.description,
    one.author,
    ...one.also,
  ]);
};

/** What a row says it is for: one of Tisty's own is told in the words the welcome told it. */
export const whyOf = (row: Row): string | undefined => {
  const own = (OFFICIAL_WHY as Readonly<Record<string, Word>>)[row.id];
  return row.official && own ? t(own) : row.says?.description;
};

export const installedFor = (rows: readonly Row[], sought: Sought): Row[] =>
  answering(
    rows.map((row) => ({ row, name: row.name, categories: row.says?.categories })),
    sought,
    ({ row }) => [
      ...(row.says?.keywords ?? []),
      whyOf(row),
      row.says?.description,
      row.says?.author,
      row.says?.account,
    ],
  ).map(({ row }) => row);
