import { useSyncExternalStore } from "react";
import type {
  BarPlace,
  CommandRunArgs,
  PluginBarItem,
  PluginBlock,
  PluginChoice,
  PluginCreate,
  PluginLocale,
  PluginTreeWords,
  PluginView,
} from "tisty-api";
import type { Contributes, OpenPlugin } from "../api/pluginOpened";
import { chainOf, onTongue } from "../locales";
import type { Grants } from "./bridge";

export const COMMAND_METHOD = "command.run";

const NOTHING: Contributes = { commands: [], views: [], bars: [], blocks: [], settings: [] };

/** Whether Tisty itself answers for it, by where it came from and never by its name. */
export const official = ({ provenance }: OpenPlugin): boolean =>
  provenance === "reviewedToChangeTisty";

// A ui permission the person did not grant turns its kind off, whatever the manifest says.
export function offered(plugin: OpenPlugin): Contributes {
  const has = (permission: string) => plugin.granted.includes(permission);
  const {
    commands,
    views,
    bars,
    blocks,
    settings = [],
    captures = [],
    sheets = [],
    create = [],
    trees = [],
    cards = [],
  } = plugin.contributes ?? NOTHING;
  return {
    commands: has("ui.commands") ? commands : [],
    views: has("ui.views") ? views : [],
    bars: has("ui.bars")
      ? bars.filter((one) => has(one.where === "block" ? "ui.blocks" : "ui.commands"))
      : [],
    blocks: has("ui.blocks") ? blocks : [],
    settings: has("settings.own") ? settings : [],
    captures: has("ui.capture") ? captures : [],
    sheets: has("ui.sheets") || has("ui.sheets-others") ? sheets : [],
    create: has("ui.blocks") ? create : [],
    trees: has("ui.trees") ? trees : [],
    cards: has("ui.cards") ? cards : [],
  };
}

// The window shows a plugin's own words in the spoken language, then in English, then the manifest's.
export function spokenAs(plugin: OpenPlugin, chain: readonly string[] = chainOf()): OpenPlugin {
  const said = chain
    .map((tag) => plugin.locales?.[tag])
    .filter((one): one is PluginLocale => one !== undefined);
  if (said.length === 0) return plugin;
  const word = (pick: (one: PluginLocale) => string | undefined, manifest: string) =>
    said.map(pick).find((one) => one !== undefined) ?? manifest;
  const {
    commands,
    views,
    bars,
    blocks,
    settings = [],
    create = [],
    trees = [],
    cards = [],
  } = plugin.contributes ?? NOTHING;
  const setting = (id: string) => said.map((one) => one.settings?.[id]);
  return {
    ...plugin,
    name: word((one) => one.name, plugin.name),
    contributes: {
      ...plugin.contributes,
      commands: commands.map((one) => ({
        ...one,
        title: word((l) => l.commands?.[one.id], one.title),
      })),
      views: views.map((one) => ({ ...one, title: word((l) => l.views?.[one.id], one.title) })),
      bars: bars.map((one) => ({
        ...one,
        title: word((l) => l.bars?.[one.id], one.title),
        ...(one.reason !== undefined && { reason: word((l) => l.reasons?.[one.id], one.reason) }),
      })),
      blocks: blocks.map((one) => ({
        ...one,
        title: word((l) => l.blocks?.[one.language], one.title),
      })),
      create: create.map((one) => ({
        ...one,
        title: word((l) => l.create?.[one.id]?.title, one.title),
        folder: one.folder && {
          ...one.folder,
          title: word((l) => l.create?.[one.id]?.folder, one.folder.title),
        },
        starts: one.starts.map((start) => ({
          ...start,
          title: word((l) => l.create?.[one.id]?.starts?.[start.id], start.title),
        })),
      })),
      trees: trees.map((one) => {
        const inTongue = <T extends PluginChoice>(
          kind: keyof PluginTreeWords,
          all?: readonly T[],
        ) =>
          all?.map((it) => ({
            ...it,
            title: word((l) => l.trees?.[one.id]?.[kind]?.[it.id], it.title),
          }));
        return {
          ...one,
          sections: inTongue("sections", one.sections),
          states: inTongue("states", one.states),
          notes: inTongue("notes", one.notes),
          actions: inTongue("actions", one.actions),
        };
      }),
      cards: cards.map((one) => ({ ...one, title: word((l) => l.cards?.[one.id], one.title) })),
      settings: settings.map((one) => {
        const words = setting(one.id);
        const first = (pick: (w: NonNullable<(typeof words)[number]>) => string | undefined) =>
          words.map((w) => (w ? pick(w) : undefined)).find((w) => w !== undefined);
        const titled = { ...one, title: first((w) => w.title) ?? one.title };
        const hint = first((w) => w.hint) ?? one.hint;
        const hinted = hint === undefined ? titled : { ...titled, hint };
        if (hinted.kind !== "choice") return hinted;
        return {
          ...hinted,
          options: hinted.options.map((option) => ({
            ...option,
            title: first((w) => w.options?.[option.id]) ?? option.title,
          })),
        };
      }),
    },
  };
}

export const grantsOf = (plugin: OpenPlugin): Grants =>
  new Map(plugin.granted.map((permission) => [permission, { permission }]));

export interface Shown<T> {
  readonly plugin: OpenPlugin;
  readonly item: T;
}

export interface Runnable {
  readonly plugin: OpenPlugin;
  readonly command: string;
  readonly title: string;
}

export const commandsOf = (plugins: readonly OpenPlugin[]): Runnable[] =>
  plugins.flatMap((plugin) =>
    offered(plugin).commands.map((one) => ({ plugin, command: one.id, title: one.title })),
  );

export const barOf = (plugins: readonly OpenPlugin[], where: BarPlace): Shown<PluginBarItem>[] =>
  plugins.flatMap((plugin) =>
    offered(plugin)
      .bars.filter((one) => one.where === where)
      .map((item) => ({ plugin, item })),
  );

export const blocksOf = (plugins: readonly OpenPlugin[]): Shown<PluginBlock>[] =>
  plugins.flatMap((plugin) => offered(plugin).blocks.map((item) => ({ plugin, item })));

export const createsOf = (plugins: readonly OpenPlugin[]): Shown<PluginCreate>[] =>
  plugins.flatMap((plugin) => offered(plugin).create?.map((item) => ({ plugin, item })) ?? []);

export const MERMAID = "mermaid";
export const isMermaid = (language: string): boolean => language === MERMAID || language === "mmd";
// The id of Tisty's own, which no other plugin can carry.
export const DIAGRAMS_PLUGIN = "diagrams";

/** What stands in for Tisty's own «New diagram»: only its own plugin does, and any other is offered beside it. */
export const isTistysDiagram = ({ plugin, item }: Shown<{ readonly language: string }>) =>
  plugin.id === DIAGRAMS_PLUGIN && item.language === MERMAID;

export const BRAIN_PLUGIN = "brainsty";

// Until the brain plugin does all the native brain view does, its view stays out of sight.
export const BRAIN_VIEW_READY: boolean = true;

export const viewsOf = (
  plugins: readonly OpenPlugin[],
  ready: boolean = BRAIN_VIEW_READY,
): Shown<PluginView>[] =>
  plugins
    .filter((plugin) => ready || plugin.id !== BRAIN_PLUGIN)
    .flatMap((plugin) => offered(plugin).views.map((item) => ({ plugin, item })));

export const brainViewOf = (
  plugins: readonly OpenPlugin[],
  ready: boolean = BRAIN_VIEW_READY,
): Shown<PluginView> | undefined =>
  ready ? viewsOf(plugins, ready).find((one) => one.plugin.id === BRAIN_PLUGIN) : undefined;

export const drawsTheBrain = (
  plugins: readonly OpenPlugin[],
  ready: boolean = BRAIN_VIEW_READY,
): boolean => brainViewOf(plugins, ready) !== undefined;

/** What a plugin says it is, in the spoken language or in English; nothing when it wrote none. */
export const aboutOf = ({ locales }: OpenPlugin, chain: readonly string[] = chainOf()) =>
  chain.map((tag) => locales?.[tag]?.description).find((one) => one !== undefined);

/** What a view is called and whose it is, said once when both have the same name. */
export const viewNames = ({ plugin, item }: Shown<PluginView>): readonly string[] =>
  item.title === plugin.name ? [item.title] : [item.title, plugin.name];

export const viewOf = (
  plugins: readonly OpenPlugin[],
  plugin: string | undefined,
  view: string | undefined,
): Shown<PluginView> | undefined =>
  viewsOf(plugins).find((one) => one.plugin.id === plugin && one.item.id === view);

type Runner = (plugin: string, asked: CommandRunArgs) => Promise<unknown>;

export interface Hosted {
  readonly plugins: readonly OpenPlugin[];
  readonly loaded: boolean;
}

let hosted: Hosted = { plugins: [], loaded: false };
let opened: readonly OpenPlugin[] | null = null;
let runner: Runner | null = null;
const listeners = new Set<() => void>();

const told = () => {
  hosted = { plugins: (opened ?? []).map((one) => spokenAs(one)), loaded: opened !== null };
  for (const one of listeners) one();
};

export function setOpen(plugins: readonly OpenPlugin[] | null) {
  opened = plugins;
  told();
}

// A change of language says the plugins again in it, as everything else in the window does.
onTongue(() => {
  if (opened !== null) told();
});

export function setRunner(next: Runner | null) {
  runner = next;
}

export const openPlugins = (): readonly OpenPlugin[] => hosted.plugins;

export const hostedNow = (): Hosted => hosted;

export function useHosted(): Hosted {
  return useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    hostedNow,
    hostedNow,
  );
}

export const runCommand = (plugin: string, asked: CommandRunArgs): Promise<unknown> =>
  runner ? runner(plugin, asked) : Promise.reject(new Error("no plugin host"));
