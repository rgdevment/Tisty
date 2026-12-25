import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { shardAsked, shardOf } from "../scripts/engines/shard.mjs";

const here = dirname(fileURLToPath(import.meta.url));

const PLUGINS = "e2e/plugins/";

const allOf = () =>
  readdirSync(here, { recursive: true })
    .map((file) => file.replaceAll("\\", "/"))
    .filter((file) => file.endsWith(".e2e.mjs"))
    .sort()
    .map((file) => join("e2e", file).replaceAll("\\", "/"));

// Every case file, in one order everywhere, so each slice of a run holds the same files on every machine.
export const casesOf = () => allOf().filter((file) => !file.startsWith(PLUGINS));

// These need a window built with `plugins` and `community_plugins` on, so they run apart, with `--plugins`.
export const pluginCasesOf = () => allOf().filter((file) => file.startsWith(PLUGINS));

// The files this run takes: all of them, or the slice `--shard 2/4` asks for.
export const filesFor = (argv, list = argv.includes("--plugins") ? pluginCasesOf() : casesOf()) => {
  const shard = shardAsked(argv);
  return shard ? shardOf(list, shard).cases : list;
};
