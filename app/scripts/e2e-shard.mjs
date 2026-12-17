// Runs one slice of the desktop scenarios, so CI can drive them on several machines at once.
// Without --shard it runs them all, which is what `npm run e2e` does.
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { shardAsked } from "./engines/shard.mjs";

const app = resolve(dirname(fileURLToPath(import.meta.url)), "..");

// Every scenario file under e2e/, in name order, the way `e2e/**/*.e2e.mjs` finds them.
export const scenariosIn = (folder) =>
  readdirSync(folder, { recursive: true })
    .map((one) => String(one).split("\\").join("/"))
    .filter((one) => one.endsWith(".e2e.mjs"))
    .sort();

// Every total-th file, so the heavy ones that sit together in the listing land on different machines.
export const sliceOf = (files, { index, total }) => files.filter((_, at) => at % total === index - 1);

const main = () => {
  let shard;
  try {
    shard = shardAsked(process.argv);
  } catch (error) {
    console.error(error.message);
    return 2;
  }
  const all = scenariosIn(resolve(app, "e2e"));
  const files = shard ? sliceOf(all, shard) : all;
  if (files.length === 0) {
    console.error(`shard ${shard.index}/${shard.total} has no scenario: there are ${all.length}`);
    return 2;
  }
  if (shard) console.log(`shard ${shard.index}/${shard.total}: ${files.length} of ${all.length} scenario files`);
  const ran = spawnSync(
    process.execPath,
    ["--test", "--test-concurrency=1", "--test-force-exit", "--test-timeout=180000", ...files.map((one) => `e2e/${one}`)],
    { cwd: app, stdio: "inherit" },
  );
  return ran.status ?? 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exit(main());
