import type { DocCard, DocRead, FolderCard, TistyMethods, AgentWhom as Whom } from "tisty-api";
import { call } from "./bridge";
import { askInTime, callInLine } from "./line";
import type { AgentHook } from "./rows";

type Read = Pick<
  TistyMethods,
  | Extract<keyof TistyMethods, `agents.get${string}` | `agents.list${string}`>
  | "agents.check"
  | "agents.planSkill"
>;
type Asked = Omit<Pick<TistyMethods, Extract<keyof TistyMethods, `agents.${string}`>>, keyof Read>;

export type EntryTurn = TistyMethods["agents.setHookEntry"]["args"]["do"];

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
export const diffOf = (id: string, path: string) => read("agents.getDiff", { id, path });
export const fileOf = (id: string, path: string, copy?: number) =>
  read("agents.getCopy", copy === undefined ? { id, path } : { id, path, copy }).then(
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
export const setHookEntry = (id: string, agent: string, path: string, what: EntryTurn) =>
  ask("agents.setHookEntry", { id, agent, path, do: what });
export const keep = (id: string, path: string, side: "file" | "tisty") =>
  ask("agents.keep", { id, path, keep: side });
export const putBack = (id: string, path: string, copy: number) =>
  ask("agents.keep", { id, path, keep: "copy", copy });
export const setHere = (id: string, here: boolean) => ask("agents.setHere", { id, here });
export const addLead = () => ask("agents.addLead", {});
export const copyRule = (id: string, to: string) => ask("agents.copyRule", { id, to });
export const moveSkill = (id: string, to: Whom) => ask("agents.moveSkill", { id, to });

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
export const copyPath = (path: string) =>
  call<null>("card.copyPath", { kind: "agent-place", path });

export const openMenu = (path: string, x: number, y: number) =>
  call<null>("card.openMenu", { kind: "agent-place", path, x, y });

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
