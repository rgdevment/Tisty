import { ANSWER_MS, simulated } from "./simulated.mjs";

const WATCHED_MS = 1_000;
const UNKNOWN_TO_CHROMIUM = "Unrecognized Content-Security-Policy directive 'webrtc'.";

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
        if ((await ask("ping", null)) === undefined) amiss.push(`did not answer Tisty in ${ANSWER_MS / 1000} s`);
        for (const { id } of entry === "index.html" ? told.contributes.commands : []) {
          if ((await ask("command.run", { command: id })) === undefined) amiss.push(`did not answer the command ${id} in ${ANSWER_MS / 1000} s`);
        }
      }
      await page.waitForTimeout(WATCHED_MS);
      if (await wentAway()) amiss.push("went to another page, which Tisty stops it for");
      said.delete(UNKNOWN_TO_CHROMIUM);
      wrong.push(...[...amiss, ...said].map((one) => `${entry}: ${one}`));
      await page.close();
    }
    return wrong;
  } finally {
    await mine.close();
  }
}
