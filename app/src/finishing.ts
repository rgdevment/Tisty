import { fencesIn, finished } from "tisty-editor/read";
import { finishingAnswered, finishingAsked, type Unfinished } from "./api/app";
import { pluginsInForce } from "./api/plugins";
import { PLUGINS } from "./featureFlags";
import { drawsMermaid } from "./plugins/handed";
import { lentAmong } from "./plugins/lending";
import {
  type BlockSource,
  blockLooks,
  pages as drawersOf,
  type Looks,
  WEB_ACROSS,
} from "./plugins/pictures";
import { askWent } from "./plugins/went";

type Fenced = (block: BlockSource) => Looks | undefined;

const fencedBy = async (asked: readonly Unfinished[]) => {
  if (!PLUGINS) return undefined;
  const pages = asked.map(({ html, lent = [] }) => ({
    fences: fencesIn(new DOMParser().parseFromString(html, "text/html")),
    lent,
  }));
  if (!pages.some(({ fences }) => fences.length)) return undefined;
  const plugins = await pluginsInForce();
  const lenders = pages.map(({ lent }) => lentAmong(plugins, lent));
  const drawers = lenders.map((to) => drawersOf(to));
  const lentFences = pages.flatMap(({ fences }, at) =>
    fences.filter(({ language }) => drawers[at].has(language)),
  );
  const looks = await blockLooks(
    lentFences.map(({ language, source }) => ({ language, source })),
    WEB_ACROSS,
    [...new Set(lenders.flat())],
  );
  return (at: number): Fenced =>
    (block) =>
      drawers[at].has(block.language) ? looks(block) : undefined;
};

// This window hosts no plugin, so it asks which are in force, and which the person turned off, rather than which are open.
const asCode = async (): Promise<boolean> => {
  if (!PLUGINS) return false;
  const [plugins, went] = await Promise.all([pluginsInForce().catch(() => null), askWent()]);
  return !drawsMermaid(undefined, { plugins: plugins ?? [], loaded: plugins !== null }, went);
};

export const finishWhatIsAsked = async (): Promise<void> => {
  try {
    const asked = await finishingAsked();
    const fenced = await fencedBy(asked).catch(() => undefined);
    const asWords = await asCode();
    const answers = [];
    for (const [at, { name, html }] of asked.entries())
      answers.push({ name, ...(await finished(html, undefined, fenced?.(at), asWords)) });
    await finishingAnswered(answers);
  } catch {
    await finishingAnswered(null);
  }
};
