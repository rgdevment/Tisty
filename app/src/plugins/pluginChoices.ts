import type { BarPlace, CommandRunArgs, PluginBarItem } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginSees, type Seen } from "../api/plugins";
import type { Choice } from "../ui/Menu";
import { barOf, commandsOf, offered, openPlugins, runCommand } from "./host";
import { countSaid, itemOf } from "./items";
import { lackingSince } from "./lacking";
import { wake } from "./onDemand";
import { notDone } from "./saying";
import { holderOf } from "./sheets";

type Context = Omit<CommandRunArgs, "command">;
type FailWith = (text: string) => void;

const PLAIN = "puzzle";

/** What could not be done is said once: a permission it lacks is already told, with the way to give it. */
export const commandSaid = (
  plugin: Pick<OpenPlugin, "id" | "name">,
  asked: CommandRunArgs,
  failWith: FailWith,
): void => {
  const lacked = lackingSince(plugin.id);
  void runCommand(plugin.id, asked).catch((problem) => {
    if (!lacked()) failWith(notDone(plugin.name, problem));
  });
};

const choice = (
  plugin: OpenPlugin,
  key: string,
  title: string,
  asked: CommandRunArgs,
  failWith: FailWith,
): Choice => ({
  key: `plugin:${plugin.id}:${key}`,
  glyph: PLAIN,
  label: title,
  hint: plugin.name,
  words: plugin.name,
  onPick: () => commandSaid(plugin, asked, failWith),
});

const holds = (item: PluginBarItem, plugin: string, seen: Seen): boolean => {
  if (!(plugin in seen.by)) return false;
  const { kinds, locked = seen.locked, archived = seen.archived } = item.when ?? {};
  const kind = seen.by[plugin];
  return (
    locked === seen.locked &&
    archived === seen.archived &&
    (!kinds || (kind !== null && kinds.includes(kind)))
  );
};

export const barChoices = (
  where: BarPlace,
  seen: Seen,
  context: Context,
  failWith: FailWith,
): Choice[] =>
  barOf(openPlugins(), where)
    .filter(({ plugin, item }) => holds(item, plugin.id, seen))
    .flatMap(({ plugin, item }): Choice[] => {
      const now = itemOf(plugin.id, "bar", item.id);
      if (now?.hidden || !item.command) return [];
      const reason = now?.disabled ? item.reason : undefined;
      const asked = { ...context, command: item.command };
      const plain = choice(plugin, item.id, item.title, asked, failWith);
      return [
        {
          ...plain,
          glyph: item.icon ?? PLAIN,
          group: plugin.name,
          hint: reason,
          mark: countSaid(now?.count),
          on: now?.active || undefined,
          onPick: reason ? () => failWith(reason) : plain.onPick,
        },
      ];
    });

// Rust may be busy with a round, and Tisty's own options never wait for it longer than this.
export const SEEN_WITHIN_MS = 300;

const seenSoon = (where: BarPlace, id: string): Promise<Seen> =>
  Promise.race([
    pluginSees(where, id),
    new Promise<never>((_ready, late) => {
      setTimeout(late, SEEN_WITHIN_MS);
    }),
  ]);

let latest = 0;

/** Whatever menu opens, the one still waiting for Rust does not open over it. */
export const dropWaiting = () => {
  latest += 1;
};

/** Opens a menu with what plugins add to it at its end; with nothing to add, at once. */
export const withBars = (
  where: Exclude<BarPlace, "view" | "block">,
  id: string,
  context: Context,
  failWith: FailWith,
  open: (theirs: Choice[]) => void,
) => {
  latest += 1;
  const mine = latest;
  const theirs = barOf(openPlugins(), where);
  if (theirs.length === 0) return open([]);
  for (const { plugin } of theirs) wake(plugin.id);
  void seenSoon(where, id)
    .then((seen) => barChoices(where, seen, context, failWith))
    .catch((): Choice[] => [])
    .then((choices) => {
      if (mine === latest) open(choices);
    });
};

/** Has a menu opened with what plugins add to it, for whoever draws it without knowing what they are. */
export type AsksBars = (open: (theirs: Choice[]) => void) => void;

/** What a plugin adds to the menu of its own entry in the sidebar. */
export const viewChoices = (plugin: string, view: string, failWith: FailWith): Choice[] =>
  barChoices(
    "view",
    { locked: false, archived: false, by: { [plugin]: null } },
    { view },
    failWith,
  );

export const sheetChoices = (kind: string, failWith: FailWith): Choice[] => {
  const plugin = openPlugins().find((one) => one.id === holderOf(kind));
  if (!plugin) return [];
  const { commands, sheets = [] } = offered(plugin);
  const menu = sheets.find((one) => one.kind === kind)?.menu ?? [];
  return menu.flatMap((id) => {
    const command = commands.find((one) => one.id === id);
    return command ? [choice(plugin, id, command.title, { command: id }, failWith)] : [];
  });
};

export const commandChoices = (context: Context, failWith: FailWith): Choice[] =>
  commandsOf(openPlugins()).map(({ plugin, command, title }) =>
    choice(plugin, command, title, { ...context, command }, failWith),
  );
