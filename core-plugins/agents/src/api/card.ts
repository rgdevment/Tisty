import type { AgentDoc } from "tisty-api";
import { call } from "../../sdk/bridge.ts";
import type { CardRead, Hooked } from "../core/card.ts";
import { folderOf } from "../core/skill-head.ts";
import { meterFor } from "../core/skill-use.ts";
import { agentDoc, hookOf, meters } from "./agents.ts";
import { textOf } from "./docs.ts";

export const resize = (height: number) => call("card.resize", { height });
export const copyText = (text: string) => call("ui.copy", { text });
export const copyPath = (path: string) => call("card.copyPath", { kind: "agent-place", path });
export const openMenu = (path: string, x: number, y: number) =>
  call("card.openMenu", { kind: "agent-place", path, x, y });

const metered = () => meters().catch(() => null);

const useOf = async (doc: AgentDoc): Promise<Pick<CardRead, "meter">> => {
  const all = await metered();
  return { meter: all?.countsSkills ? meterFor(all.skills, folderOf(doc)) : undefined };
};

const hookedOf = async (id: string): Promise<Pick<CardRead, "hook">> => {
  const [look, all] = await Promise.all([hookOf(id), metered()]);
  const meter = all?.hooks.find((one) => one.doc === id);
  const hook: Hooked = { look, meter, measured: all?.countsSkills ?? false };
  return { hook };
};

const moreOf = async (
  doc: AgentDoc,
  id: string,
  seesHooks: boolean,
): Promise<Partial<CardRead>> => {
  if (doc.kind === "skill") return useOf(doc);
  if (doc.kind !== "hook" || !seesHooks) return {};
  return hookedOf(id).catch((why: unknown) => ({ hookFailed: why }));
};

/** All the card says of a document, or null for one that carries nothing of an assistant. */
export async function readCard(id: string, seesHooks: boolean): Promise<CardRead | null> {
  const doc = await agentDoc(id);
  if (!doc) return null;
  const words = textOf(id).then(
    (body) => ({ body }),
    (why: unknown) => ({ body: null, bodyFailed: why }),
  );
  const [read, more] = await Promise.all([words, moreOf(doc, id, seesHooks)]);
  return { doc, ...read, ...more };
}
