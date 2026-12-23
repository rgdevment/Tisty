import type {
  AgentHook,
  AgentsHooksMethods,
  AgentsMethods,
  AgentsResolveMethods,
  AgentsWriteMethods,
  DocCard,
  DocRead,
  FolderCard,
  AgentWhom as Whom,
} from "tisty-api";
import { call } from "./bridge";
import { askInTime, callInLine } from "./line";
import { CARD_OPEN_MENU } from "./provisional";

type Read = AgentsMethods &
  Pick<AgentsResolveMethods, "agents.getDiff" | "agents.getCopy"> &
  Pick<AgentsHooksMethods, "agents.getHook" | "agents.listHooks">;
type Asked = Pick<AgentsResolveMethods, "agents.keep"> &
  AgentsWriteMethods &
  Omit<AgentsHooksMethods, "agents.getHook" | "agents.listHooks">;

export type EntryTurn = AgentsHooksMethods["agents.setHookEntry"]["args"]["do"];

const read = <M extends keyof Read>(method: M, args: Read[M]["args"]): Promise<Read[M]["value"]> =>
  callInLine(method, args);

const ask = <M extends keyof Asked>(
  method: M,
  args: Asked[M]["args"],
): Promise<Asked[M]["value"]> => askInTime(method, args);

export const agentsState = () => read("agents.check", {});
export const agentRows = () => read("agents.list", {}).then((one) => one.items);
export const agentDoc = (id: string) => read("agents.get", { id });
export const planOf = (name: string, to: Whom, from?: Whom) =>
  read("agents.planSkill", from ? { name, from, to } : { name, to }).then((one) => one.items);
export const meters = () => read("agents.getMeters", {});
export const diffOf = (id: string, at: string) => read("agents.getDiff", { id, at });
export const fileOf = (id: string, at: string, copy?: number) =>
  read("agents.getCopy", copy === undefined ? { id, at } : { id, at, copy }).then(
    (one) => one.body,
  );
export const hookOf = (id: string, distro?: string) =>
  read("agents.getHook", distro ? { id, distro } : { id });

export const hooksHeld = async (): Promise<readonly AgentHook[]> => {
  const said = await read("agents.listHooks", { kind: "tisty" });
  return said.items.filter((one): one is AgentHook => "id" in one);
};
export const createSkill = (everyone: boolean) => ask("agents.createSkill", { everyone });
export const createHook = () => ask("agents.createHook", { kind: "new" });
export const createRule = (to: string) => ask("agents.createRule", { to });
export const setHook = (id: string, on: boolean, distro?: string) =>
  ask("agents.setHook", distro ? { id, on, distro } : { id, on });
export const runHook = (id: string, distro?: string) =>
  ask("agents.runHook", distro ? { id, distro } : { id });
export const setHookEntry = (id: string, agent: string, at: string, what: EntryTurn) =>
  ask("agents.setHookEntry", { id, agent, at, do: what });
export const keep = (id: string, at: string, side: "file" | "tisty") =>
  ask("agents.keep", { id, at, keep: side });
export const putBack = (id: string, at: string, copy: number) =>
  ask("agents.keep", { id, at, keep: "copy", copy });
export const setHere = (id: string, here: boolean) => ask("agents.setHere", { id, here });
export const addLead = () => ask("agents.addLead", {});
export const copyRule = (id: string, to: string) => ask("agents.copyRule", { id, to });
export const moveSkill = (id: string, to: Whom) => ask("agents.moveSkill", { ids: [id], to });

const PAGES_AT_MOST = 20;

export const wordsOf = async (id: string): Promise<string> => {
  let text = "";
  let after: string | null = null;
  for (let page = 0; page < PAGES_AT_MOST; page += 1) {
    const said: DocRead = await callInLine("docs.get", after ? { id, after } : { id });
    text += said.body.text;
    after = said.next;
    if (!after) break;
  }
  return text;
};

export const copyText = (text: string) => call<null>("ui.copy", { text });
export const copyPath = (at: string) => call<null>("card.copyPath", { at });

export const openMenu = (at: string, x: number, y: number) =>
  call<null>(CARD_OPEN_MENU, { at, x, y });

export const open = (id: string) => call<null>("ui.open", { kind: "doc", id });

interface Page<T> {
  readonly items: readonly T[];
  readonly next: string | null;
}

const listed = async <T>(method: string, args: object): Promise<T[]> => {
  const all: T[] = [];
  let after: string | null = null;
  for (let page = 0; page < PAGES_AT_MOST; page += 1) {
    const said: Page<T> = await callInLine(method, after ? { ...args, after } : args);
    all.push(...said.items);
    after = said.next;
    if (!after) break;
  }
  return all;
};

export const foldersHeld = () => listed<FolderCard>("docs.listFolders", {});
export const docsIn = (folder: string) => listed<DocCard>("docs.list", { folder });
