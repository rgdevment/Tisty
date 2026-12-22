import { readFileSync, writeFileSync } from "node:fs";

export const LIST_AT_MOST = 12 * 1024;
export const FEED_AT_MOST = 13 * 1024;
const NEXT_VERSION_MAY_ADD = 256;

const TOLD = ["body", "signature"];

export const serialOf = (list) => {
  if (list === null || list === undefined) return 0;
  if (typeof list !== "object" || TOLD.some((one) => typeof list[one] !== "string"))
    throw new Error("a list of keys is { body, signature }, or null while there is none");
  const weight = Buffer.byteLength(JSON.stringify(list));
  if (weight > LIST_AT_MOST) throw new Error(`the list of keys weighs ${weight} bytes, and it may weigh ${LIST_AT_MOST}`);
  const { serial } = JSON.parse(list.body).said ?? {};
  if (!Number.isSafeInteger(serial) || serial < 1) throw new Error("the list of keys names no serial");
  return serial;
};

export const newest = (lists) =>
  lists.reduce((best, one) => (serialOf(one) > serialOf(best) ? one : best), null);

export const carrying = (manifest, list) => {
  const { pluginKeys: _, ...rest } = manifest;
  const said = `${JSON.stringify(list === null ? rest : { ...rest, pluginKeys: list }, null, 2)}\n`;
  const weight = Buffer.byteLength(said);
  if (weight > FEED_AT_MOST) throw new Error(`the manifest would weigh ${weight} bytes, and it may weigh ${FEED_AT_MOST}`);
  return said;
};

export const fits = (manifest, list) => {
  const weight = Buffer.byteLength(carrying(manifest, list)) + NEXT_VERSION_MAY_ADD;
  if (weight > FEED_AT_MOST) throw new Error(`the manifest would weigh up to ${weight} bytes, and it may weigh ${FEED_AT_MOST}`);
  return serialOf(list);
};

const main = (args) => {
  const read = (one) => JSON.parse(readFileSync(one, "utf8"));
  const [at, ...files] = args;
  if (!at || files.length === 0) throw new Error("name the manifest, or --fits, and at least one list");
  if (at === "--fits") {
    const [manifest, ...lists] = files.map(read);
    if (lists.length === 0) throw new Error("name the manifest, and at least one list");
    for (const one of [manifest.pluginKeys ?? null, ...lists]) console.log(`the list of keys ${fits(manifest, one) || "of nobody yet"} fits`);
    return;
  }
  const manifest = read(at);
  const list = newest([manifest.pluginKeys ?? null, ...files.map(read)]);
  writeFileSync(at, carrying(manifest, list));
  console.log(`the feed carries the list of keys ${serialOf(list) || "of nobody yet"}`);
};

if (process.argv[1]?.endsWith("feed-plugin-keys.mjs")) {
  try {
    main(process.argv.slice(2));
  } catch (why) {
    console.error(`::error::${why.message}`);
    process.exitCode = 1;
  }
}
