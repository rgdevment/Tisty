import { pluginStoppedByTisty } from "../api/plugins";
import { stored, useStored } from "../stored";
import { holdsWordsOf } from "./writing";

/** What a page asked to write and Tisty could not, with that page gone: nobody else is left to tell the person. */
export interface Unlanded {
  readonly plugin: string;
  readonly name: string;
  // What the person may have written in it, or null when it is only the plugin's own.
  readonly words: string | null;
  // What it was to replace, which a later write that lands makes good.
  readonly over: string | null;
}

// A value of the plugin itself, or words that are still where they were.
const SAYS_NOTHING = /^(?:store\.|docs\.(?:moveEntry|unflag)$)/;

const isUnlanded = (one: unknown): one is Unlanded => {
  const { plugin, name, words, over } = (one ?? {}) as Record<string, unknown>;
  return (
    typeof plugin === "string" &&
    typeof name === "string" &&
    (words === null || typeof words === "string") &&
    (over === null || typeof over === "string")
  );
};

const kept = stored<{ readonly all: readonly Unlanded[] }>("tisty.unlanded", ({ all }) => ({
  all: Array.isArray(all) ? all.filter(isUnlanded) : [],
}));

// The window of a block shows no notice and shares the list, so each window hears what the other puts in it.
kept.subscribe(() => undefined);

const wordsIn = (args: Record<string, unknown>): string | null => {
  const { title, text, steps, add } = args;
  const said = [title, text, steps, add].flat().filter((one) => typeof one === "string");
  return said.join("\n\n").trim() || null;
};

const overWhat = (method: string, args: Record<string, unknown>): string | null => {
  if (method === "docs.update") return `doc ${args.id}`;
  return method.startsWith("store.") ? `store ${args.key}` : null;
};

const replaced = (plugin: string, over: string | null): readonly Unlanded[] =>
  kept.current().all.filter((one) => over === null || one.plugin !== plugin || one.over !== over);

const argsOf = (args: unknown) => (args ?? {}) as Record<string, unknown>;

const codeOf = (why: unknown) => (why as { code?: unknown } | null)?.code;

export const wasStopped = (why: unknown): boolean => codeOf(why) === "stopped";

const asking = new Map<string, Promise<boolean>>();

const stoppedByTisty = (plugin: string): Promise<boolean> => {
  const asked =
    asking.get(plugin) ??
    pluginStoppedByTisty(plugin)
      .catch(() => true)
      .finally(() => asking.delete(plugin));
  asking.set(plugin, asked);
  return asked;
};

export function unlanded(
  { id: plugin, name }: { readonly id: string; readonly name: string },
  method: string,
  args: unknown,
  why: unknown,
  failed = false,
): void {
  if (codeOf(why) === "timeout") return;
  const said = argsOf(args);
  // The sheet still holds newer words of that document, and lands them or keeps them aside itself.
  if (method === "docs.update" && holdsWordsOf(plugin, String(said.id))) return;
  const over = overWhat(method, said);
  const words = SAYS_NOTHING.test(method) ? null : wordsIn(said);
  const tell = () => {
    kept.put({ all: [...replaced(plugin, over), { plugin, name, words, over }] });
  };
  if (failed || !wasStopped(why)) tell();
  else void stoppedByTisty(plugin).then((so) => (so ? tell() : undefined));
}

// What a page held and never asked to write, with that page stopped: only Tisty still has it. False when there was no room to keep it.
export const leftHeld = (
  { id: plugin, name }: { readonly id: string; readonly name: string },
  words: string,
): boolean => kept.put({ all: [...kept.current().all, { plugin, name, words, over: null }] });

// A write already on its way when its page stopped may still land the very words that were left.
export const leftLanded = (plugin: string, words: string): void => {
  const { all } = kept.current();
  const left = all.filter((one) => one.plugin !== plugin || one.words !== words);
  if (left.length !== all.length) kept.put({ all: left });
};

export function landed(plugin: string, method: string, args: unknown): void {
  const over = overWhat(method, argsOf(args));
  const left = replaced(plugin, over);
  if (left.length !== kept.current().all.length) kept.put({ all: left });
}

export const letUnlandedGo = (plugin: string): void => {
  kept.put({ all: kept.current().all.filter((one) => one.plugin !== plugin) });
};

export const useUnlanded = (): readonly Unlanded[] => useStored(kept).all;
