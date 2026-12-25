import { fencesIn, finished } from "tisty-editor/read";
import { finishingAnswered, finishingAsked, type Unfinished } from "./api/app";
import type { OpenPlugin } from "./api/pluginOpened";
import { pluginsInForce } from "./api/plugins";
import { PLUGINS } from "./featureFlags";
import { meantDrawn } from "./plugins/handed";
import { lentAmong } from "./plugins/lending";
import {
  type BlockSource,
  blockLooks,
  pages as drawersOf,
  type Looks,
  WEB_ACROSS,
} from "./plugins/pictures";
import { askWent, type Official } from "./plugins/went";

type Fenced = (block: BlockSource) => Looks | undefined;

// This window hosts no plugin, so it asks which are in force, and which the person turned off, rather than which are open.
type InForce = {
  readonly plugins: readonly OpenPlugin[];
  readonly went: readonly Official[];
};

const inForce = async (): Promise<InForce> => {
  if (!PLUGINS) return { plugins: [], went: [] };
  const [plugins, went] = await Promise.all([pluginsInForce().catch(() => null), askWent()]);
  return { plugins: plugins ?? [], went };
};

const fencedBy = async (
  asked: readonly Unfinished[],
  { plugins, went }: InForce,
): Promise<(at: number) => Fenced> => {
  const pages = asked.map(({ html, lent = [] }) => ({
    fences: fencesIn(new DOMParser().parseFromString(html, "text/html"), true),
    drawers: drawersOf(lentAmong(plugins, lent)),
    lent: lentAmong(plugins, lent),
  }));
  const wanted = pages.flatMap(({ fences, drawers }) =>
    fences.filter(({ language }) => drawers.has(language)),
  );
  const looks = wanted.length
    ? await blockLooks(
        wanted.map(({ language, source }) => ({ language, source })),
        WEB_ACROSS,
        [...new Set(pages.flatMap(({ lent }) => lent))],
      ).catch(() => () => null)
    : () => null;
  return (at) => (block) => {
    const { drawers } = pages[at];
    if (drawers.has(block.language)) return looks(block);
    return block.source.trim() && meantDrawn(block.language, drawers, went) ? null : undefined;
  };
};

export const finishWhatIsAsked = async (): Promise<void> => {
  try {
    const asked = await finishingAsked();
    const fenced = await fencedBy(asked, await inForce());
    const answers = [];
    for (const [at, { name, html }] of asked.entries())
      answers.push({ name, ...(await finished(html, undefined, fenced(at), true)) });
    await finishingAnswered(answers);
  } catch {
    await finishingAnswered(null);
  }
};
