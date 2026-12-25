import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { answered, api, filesOf, pluginIn } from "./issue-first.mjs";

const OF_A_PLUGIN = /\/(?:manifest|source)\.json$/;

/** Which terms a pull request is signed under: those of a plugin when it touches nothing but the two files of one, the CLA for anything else. */
export const asked = async (get, repo, number) => {
  const path = `repos/${repo}/pulls/${number}`;
  const { changed_files: count } = await answered(get, path);
  if (count > 2) return "cla";
  const files = await filesOf(get, path, count);
  return pluginIn(files) && files.every(({ filename }) => OF_A_PLUGIN.test(filename)) ? "plugin" : "cla";
};

/** Asks GitHub again after each wait while it does not answer well. */
export const patient = (get, waits = [2000, 8000, 20000]) => async (path) => {
  for (const wait of waits) {
    const answer = await get(path).catch(() => null);
    if (answer?.ok) return answer;
    await sleep(wait);
  }
  return get(path);
};

// No guess when GitHub does not answer: a signature read against the wrong terms would be lost in silence.
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { GITHUB_REPOSITORY: repo, NUMBER: number } = process.env;
  try {
    console.log(`terms=${await asked(patient(api), repo, number)}`);
  } catch (error) {
    console.error(`::error::its files could not be read, so nothing was asked nor signed; run it again: ${error.message}`);
    process.exitCode = 1;
  }
}
