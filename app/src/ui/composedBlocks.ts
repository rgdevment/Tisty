import type { OpenPlugin } from "../api/pluginOpened";
import { languageOf } from "../plugins/blocks";
import { blockPictures, type Picture, pages, pictureKey, WEB_ACROSS } from "../plugins/pictures";
import { pictureFigure } from "./pictureFigure";

const FENCES = "figure.code > pre > code[class*='language-']";
const KEPT_AT_MOST = 64;
const kept = new Map<string, Picture>();

const keep = (key: string, picture: Picture) => {
  kept.set(key, picture);
  if (kept.size > KEPT_AT_MOST) kept.delete(kept.keys().next().value as string);
};

/** The blocks of a task's words that a plugin draws, as pictures: no page of a plugin runs among them. */
export const composedBlocks = (holder: HTMLElement, plugins: readonly OpenPlugin[]) => {
  const drawers = pages(plugins);
  const blocks = Array.from(holder.querySelectorAll(FENCES)).flatMap((code) => {
    const [figure, language] = [code.closest("figure"), languageOf(code)];
    const source = code.textContent ?? "";
    return figure && language && drawers.has(language) && source.trim()
      ? [{ language, source, code: figure, shown: figure as Element }]
      : [];
  });
  const draw = async (dark: boolean, live: () => boolean): Promise<void> => {
    if (!blocks.length) return;
    const across = holder.clientWidth || WEB_ACROSS;
    const keyOf = (one: (typeof blocks)[number]) => `${dark}\n${across}\n${pictureKey(one)}`;
    const missing = blocks.filter((one) => !kept.has(keyOf(one)));
    const fresh = await blockPictures(missing, across, plugins, dark);
    for (const one of missing) {
      const picture = fresh.get(pictureKey(one));
      if (picture) keep(keyOf(one), picture);
    }
    if (!live()) return;
    for (const one of blocks) {
      const picture = kept.get(keyOf(one));
      if (one.shown !== one.code) one.shown.replaceWith(one.code);
      one.shown = picture ? pictureFigure(one.code, picture) : one.code;
    }
  };
  return { draw };
};
