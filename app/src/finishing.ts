import { fencesIn, finished } from "tisty-editor/read";
import { finishingAnswered, finishingAsked, type Unfinished } from "./api/app";
import type { OpenPlugin } from "./api/pluginOpened";
import { pluginsInForce } from "./api/plugins";
import { PLUGINS } from "./featureFlags";
import { meantDrawn, tistyDrawsIn } from "./plugins/handed";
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
  /** Whether Tisty leaves the diagrams as their code, for a plugin to draw. */
  readonly asWords: boolean;
};

const inForce = async (): Promise<InForce> => {
  if (!PLUGINS) return { plugins: [], went: [], asWords: false };
  const [plugins, went] = await Promise.all([pluginsInForce().catch(() => null), askWent()]);
  const known = { plugins: plugins ?? [], loaded: plugins !== null };
  return { plugins: known.plugins, went, asWords: !tistyDrawsIn(undefined, known, went) };
};

const fencedBy = async (
  asked: readonly Unfinished[],
  { plugins, went, asWords }: InForce,
): Promise<(at: number) => Fenced> => {
  const pages = asked.map(({ html, lent = [] }) => ({
    fences: fencesIn(new DOMParser().parseFromString(html, "text/html"), asWords),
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
    const force = await inForce();
    const fenced = await fencedBy(asked, force);
    const answers = [];
    for (const [at, { name, html }] of asked.entries())
      answers.push({ name, ...(await finished(html, undefined, fenced(at), force.asWords)) });
    await finishingAnswered(answers);
  } catch {
    await finishingAnswered(null);
  }
};
