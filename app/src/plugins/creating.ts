import type { PluginCreate } from "tisty-api";
import type { Viewed } from "../api/app";
import { pluginBlock, pluginStart } from "../api/plugins";
import { locale } from "../locales";
import { MERMAID } from "./handed";
import { blocksOf, createFor, createsOf, openPlugins, type Shown } from "./host";

const ASKS = "create:";

export type Creating = Shown<PluginCreate>;
export type CreateAsked = `create:${string}`;

export const askedAs = ({ plugin, item }: Creating): CreateAsked =>
  `${ASKS}${plugin.id}/${item.id}`;

export const createAsked = (kind: string): Creating | undefined => {
  if (kind === "diagram" || kind === "diagramFrom") return createFor(openPlugins(), MERMAID);
  return createsOf(openPlugins()).find((one) => askedAs(one) === kind);
};

export const startedAs = ({ plugin, item }: Creating, start: string) =>
  pluginStart(plugin.id, item.id, start, locale().split("-")[0]);

export const openedIn = async (
  { plugin, item }: Creating,
  paper: Viewed,
  at: number,
  nth: number,
  source: string,
): Promise<void> => {
  const block = blocksOf([plugin]).find((one) => one.item.language === item.language);
  if (!block?.item.window) return;
  await pluginBlock({
    kind: "open",
    paper,
    at,
    nth,
    source,
    plugin: plugin.id,
    language: item.language,
  });
};
