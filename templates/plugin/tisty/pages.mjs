import { ANSWER_MS, simulated } from "./simulated.mjs";

// How long a page is watched for errors once it answered.
const WATCHED_MS = 1_000;
// Chromium says this of Tisty's own policy, which names a directive it does not know yet: nothing the plugin did.
const OURS = "Unrecognized Content-Security-Policy directive 'webrtc'.";

/** Opens each page the manifest names as Tisty would, and tells what went wrong in any of them. */
export async function opened(built, told) {
  if (told.entries.length === 0) return [];
  const mine = await simulated({ built, told });
  const wrong = [];
  try {
    for (const entry of told.entries) {
      const { page, said, loaded, ask, wentAway } = await mine.open(entry);
      const amiss = [];
      if (!loaded) amiss.push(`did not load in ${ANSWER_MS / 1000} s`);
      else {
        // Any answer will do: here nothing was written yet, and a command may have nothing to do.
        if ((await ask("ping", null)) === undefined) amiss.push(`did not answer Tisty in ${ANSWER_MS / 1000} s`);
        for (const { id } of entry === "index.html" ? told.contributes.commands : []) {
          if ((await ask("command", { command: id })) === undefined) amiss.push(`did not answer the command ${id} in ${ANSWER_MS / 1000} s`);
        }
      }
      await page.waitForTimeout(WATCHED_MS);
      if (await wentAway()) amiss.push("went to another page, which Tisty stops it for");
      said.delete(OURS);
      wrong.push(...[...amiss, ...said].map((one) => `${entry}: ${one}`));
      await page.close();
    }
    return wrong;
  } finally {
    await mine.close();
  }
}
