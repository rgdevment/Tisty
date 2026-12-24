import type { LinkGroup } from "tisty-api";
import { docAddress } from "../api/documents";
import { taskAddress } from "../api/tasks";

type Groups = () => readonly LinkGroup[];

const NONE: Groups = () => [];
let groupsNow: Groups = NONE;

export const setGroups = (next: Groups | null) => {
  groupsNow = next ?? NONE;
};

const isRecord = (said: unknown): said is Record<string, unknown> =>
  typeof said === "object" && said !== null && !Array.isArray(said);

// Only the folders and lists the plugin's own nodes stand in are named: one it does not reach stays unsaid.
export function withGroups(value: unknown): unknown {
  if (!isRecord(value) || !Array.isArray(value.nodes)) return value;
  const used = new Set(
    value.nodes.flatMap((one: unknown) =>
      isRecord(one) && typeof one.group === "string" ? [one.group] : [],
    ),
  );
  const groups = groupsNow()
    .filter((one) => used.has(one.id))
    .map(({ id, name, color, agents }) => ({ id, name, color: color || null, agents }));
  return { ...value, groups };
}

export async function withAddress(value: unknown): Promise<unknown> {
  if (!isRecord(value) || typeof value.id !== "string") return value;
  if (value.kind === "task") return { ...value, address: taskAddress(value.id) };
  if (value.kind !== "doc" && value.kind !== "page") return value;
  return docAddress(value.id).then(
    (address) => ({ ...value, address }),
    () => value,
  );
}

// Only what the window names its own way, the agents' folders: of the rest its copy may be older than this answer.
export function withNames(value: unknown): unknown {
  if (!isRecord(value) || !Array.isArray(value.items)) return value;
  const known = new Map(
    groupsNow()
      .filter((one) => one.agents)
      .map((one) => [one.id, one]),
  );
  const items = value.items.map((one: unknown) => {
    const group = isRecord(one) && typeof one.id === "string" ? known.get(one.id) : undefined;
    return isRecord(one) && group ? { ...one, name: group.name, color: group.color || null } : one;
  });
  return { ...value, items };
}

export const seen = (method: string, value: unknown): unknown | Promise<unknown> => {
  if (method === "tasks.listLists" || method === "docs.listFolders") return withNames(value);
  if (method === "links.getNetwork") return withGroups(value);
  return method === "links.getCard" ? withAddress(value) : value;
};
