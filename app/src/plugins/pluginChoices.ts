import type { BarPlace, CommandAsked, OpenPlugin } from "tisty-api";
import { fill } from "../locales";
import type { Choice } from "../ui/Menu";
import { barOf, commandsOf, offered, openPlugins, runCommand } from "./host";
import { holderOf } from "./sheets";

type Context = Omit<CommandAsked, "command">;

const choice = (
  plugin: OpenPlugin,
  key: string,
  title: string,
  asked: CommandAsked,
  failWith: (text: string) => void,
): Choice => ({
  key: `plugin:${plugin.id}:${key}`,
  glyph: "puzzle",
  label: title,
  hint: plugin.name,
  words: plugin.name,
  onPick: () =>
    void runCommand(plugin.id, asked).catch(() => failWith(fill("pluginNoAnswer", plugin.name))),
});

export const barChoices = (
  where: BarPlace,
  context: Context,
  failWith: (text: string) => void,
): Choice[] =>
  barOf(openPlugins(), where).map(({ plugin, item }, at) => ({
    ...choice(plugin, item.id, item.title, { ...context, command: item.command }, failWith),
    apart: at === 0,
  }));

export const sheetChoices = (kind: string, failWith: (text: string) => void): Choice[] => {
  const plugin = openPlugins().find((one) => one.id === holderOf(kind));
  if (!plugin) return [];
  const { commands, sheets = [] } = offered(plugin);
  const menu = sheets.find((one) => one.kind === kind)?.menu ?? [];
  return menu.flatMap((id) => {
    const command = commands.find((one) => one.id === id);
    return command ? [choice(plugin, id, command.title, { command: id }, failWith)] : [];
  });
};

export const commandChoices = (context: Context, failWith: (text: string) => void): Choice[] =>
  commandsOf(openPlugins()).map(({ plugin, command, title }) =>
    choice(plugin, command, title, { ...context, command }, failWith),
  );
