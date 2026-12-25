import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { KIT, leftIn, printOf, printsOf, touched } from "./kit.mjs";
import { real } from "./reading.mjs";

const REPOSITORY = "https://github.com/rgment-dev/Tisty";
const PLACE = "create-tisty-plugin/template/sdk";
const TAG = /refs\/tags\/(plugin-api-v(\d+)\.(\d+)\.(\d+))$/;
// Set by git for its hooks, they would turn what is asked of the copy into something done to the author's repository.
const OF_A_HOOK = /^GIT_(?:DIR|WORK_TREE|INDEX_FILE|COMMON_DIR|OBJECT_DIRECTORY|ALTERNATE_OBJECT_DIRECTORIES|PREFIX|NAMESPACE)$/;
const ENV = Object.fromEntries(Object.entries(process.env).filter(([name]) => !OF_A_HOOK.test(name)));

function git(...args) {
  const said = spawnSync("git", args, { encoding: "utf8", env: { ...ENV, GIT_TERMINAL_PROMPT: "0" } });
  if (said.status !== 0) throw new Error(`git ${args[0]} failed: ${(said.stderr || String(said.error)).trim()}`);
  return said.stdout;
}

/// The newest version of the API published with this major, which is the one that breaks nothing, or none.
export function newest(refs, major) {
  const all = refs
    .split(/\r?\n/)
    .map((line) => TAG.exec(line))
    .filter((one) => one && Number(one[2]) === major)
    .sort((one, other) => other[3] - one[3] || other[4] - one[4]);
  return all[0]?.[1];
}

function brought(from, ref, room) {
  git("clone", "--quiet", "--depth", "1", "--filter=blob:none", "--no-checkout", "--branch", ref, from, room);
  git("-C", room, "sparse-checkout", "set", "--no-cone", `/${PLACE}/`);
  git("-C", room, "checkout", "--quiet");
  const theirs = join(room, PLACE);
  if (!existsSync(theirs) || touched(theirs).length > 0) throw new Error(`the sdk/ of ${ref} did not come whole, and nothing was changed`);
  return theirs;
}

const apiOf = (kit) => JSON.parse(readFileSync(join(kit, "rules.json"), "utf8")).api;
const isAhead = (api, ref) => api.localeCompare(ref.slice(ref.lastIndexOf("v") + 1), "en", { numeric: true }) > 0;

const withList = (kit) => ({ ...printsOf(kit), ...(existsSync(join(kit, KIT)) && { [KIT]: printOf(readFileSync(join(kit, KIT), "utf8")) }) });

/// What tells one from the other among the files of Tisty, and which of those the author wrote in. Files of their own are left out.
function apart(kit, theirs) {
  const [left, mine, next] = [leftIn(kit), withList(kit), withList(theirs)];
  const changed = [...new Set([...Object.keys(left), ...Object.keys(next)])].filter((name) => mine[name] !== next[name]).sort();
  return { changed, edited: changed.filter((name) => name !== KIT && mine[name] !== undefined && mine[name] !== left[name]) };
}

function put(from, to) {
  if (!existsSync(from)) return rmSync(to, { force: true });
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

/// Leaves these files as they are in the other folder, all of them or none.
export function replaced(kit, theirs, names) {
  const before = mkdtempSync(join(tmpdir(), "tisty-sdk-before-"));
  for (const name of names) if (existsSync(join(kit, name))) put(join(kit, name), join(before, name));
  const written = [];
  try {
    for (const name of names) {
      written.push(name);
      put(join(theirs, name), join(kit, name));
    }
  } catch (why) {
    // The one that failed may not have changed at all, and may fail again.
    const [last, ...rest] = written.reverse();
    const stuck = [...rest, last].filter((name) => {
      try {
        put(join(before, name), join(kit, name));
      } catch {
        return withList(kit)[name] !== withList(before)[name];
      }
      return false;
    });
    if (stuck.length > 0) throw new Error(`${why.message}. These files could not be left as they were, and are in ${before}: ${stuck.join(", ")}`);
    rmSync(before, { recursive: true, force: true });
    throw new Error(`${why.message}. sdk/ is as it was`);
  }
  rmSync(before, { recursive: true, force: true });
}

/// Brings sdk/ to the last one Tisty published, or only tells what would change. It never goes back to an older one.
export function updated(kit, { from = REPOSITORY, only = "bring", anyway = false } = {}) {
  const api = apiOf(kit);
  const ref = newest(git("ls-remote", "--tags", "--refs", from), Number(api.split(".")[0]));
  if (!ref) return { is: "unpublished", api };
  if (isAhead(api, ref)) return { is: "ahead", ref };
  const room = mkdtempSync(join(tmpdir(), "tisty-sdk-"));
  try {
    const theirs = brought(from, ref, room);
    const { changed, edited } = apart(kit, theirs);
    if (changed.length === 0) return { is: "current", ref };
    if (only === "look") return { is: "behind", ref, changed };
    if (edited.length > 0 && !anyway) return { is: "edited", ref, edited };
    replaced(kit, theirs, changed);
    return { is: "brought", ref, changed };
  } finally {
    rmSync(room, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}

const listed = (files) => files.map((one) => `\n   sdk/${one}`).join("");
const TOLD = {
  unpublished: ({ api }) => `ok no version of the API ${api.split(".")[0]} is published yet: sdk/ stays as it is`,
  ahead: ({ ref }) => `ok sdk/ is newer than ${ref}, the last one published, and stays as it is`,
  current: ({ ref }) => `ok sdk/ is the one of ${ref}, the last one published`,
  edited: ({ ref, edited }) => `x  nothing was changed. You wrote in these files, and the ones of ${ref} would go over them:${listed(edited)}
   Move what is yours to src/, or bring them anyway with npm run update -- --anyway`,
  behind: ({ ref, changed }) =>
    `${process.env.GITHUB_ACTIONS ? "::warning::" : "!  "}sdk/ is not the one of ${ref}, the last one published. Run npm run update, and look at what changed:${listed(changed)}`,
  brought: ({ ref, changed }) => `ok sdk/ is now the one of ${ref}. Look at what changed, and run npm install and npm run check:${listed(changed)}`,
};

if (process.argv[1] && real(process.argv[1]) === real(fileURLToPath(import.meta.url))) {
  const args = process.argv.slice(2);
  const at = args.indexOf("--from");
  const how = { only: args.includes("--check") ? "look" : "bring", anyway: args.includes("--anyway"), ...(at >= 0 && { from: args[at + 1] }) };
  try {
    const found = updated(resolve(import.meta.dirname), how);
    console.log(TOLD[found.is](found));
    if (found.is === "edited") process.exitCode = 1;
  } catch (why) {
    console.error(`x  ${why.message}`);
    process.exitCode = 1;
  }
}
