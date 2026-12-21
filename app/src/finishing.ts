import { fencesIn, finished } from "tisty-editor/read";
import { finishingAnswered, finishingAsked, type Unfinished } from "./api/app";
import { pluginsInForce } from "./api/plugins";
import { PLUGINS } from "./featureFlags";
import { blockLooks, WEB_ACROSS } from "./plugins/pictures";

const fencedBy = async (asked: readonly Unfinished[]) => {
  if (!PLUGINS) return undefined;
  const fences = asked.flatMap(({ html }) =>
    fencesIn(new DOMParser().parseFromString(html, "text/html")),
  );
  if (!fences.length) return undefined;
  return blockLooks(
    fences.map(({ language, source }) => ({ language, source })),
    WEB_ACROSS,
    await pluginsInForce(),
  );
};

export const finishWhatIsAsked = async (): Promise<void> => {
  try {
    const asked = await finishingAsked();
    const fenced = await fencedBy(asked).catch(() => undefined);
    const answers = [];
    for (const { name, html } of asked)
      answers.push({ name, ...(await finished(html, undefined, fenced)) });
    await finishingAnswered(answers);
  } catch {
    await finishingAnswered(null);
  }
};
