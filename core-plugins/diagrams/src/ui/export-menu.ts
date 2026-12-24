import { type ImageKind, WAYS, type WayName } from "../core/ways.ts";
import type { Words } from "../words/index.ts";
import { type Draw, fontNow } from "./drawing.ts";
import { menu } from "./menu.ts";
import { svgFor } from "./studio/read";

export interface Images {
  /** Saves a drawing where the person chooses, and tells whether they did. */
  save(kind: ImageKind, svg: string): Promise<boolean>;
  copy(svg: string): Promise<void>;
}

interface Exported {
  readonly source: string;
  readonly dark: boolean;
  readonly draw: Draw;
  readonly images: Images;
}

interface Hears {
  /** What went well, for the page to say. */
  done(said: string): void;
  /** What did not, for the page to say. */
  failed(said: string): void;
  /** The menu is gone, and whether the keys go back to what opened it. */
  closed(back: boolean): void;
}

// Tisty takes a file or a copy only within a second of the press, so each look is drawn as the menu opens.
function drawnAhead({ source, draw }: Exported) {
  const drawn = async (dark: boolean, ground: boolean) =>
    (await svgFor(source, dark, ground, fontNow(), draw)).svg;
  const looks = [
    { dark: false, ground: true },
    { dark: true, ground: true },
    { dark: false, ground: false },
  ].map((look) => ({ ...look, svg: drawn(look.dark, look.ground) }));
  for (const { svg } of looks) svg.catch(() => {});
  return (dark: boolean, ground: boolean): Promise<string> =>
    looks.find((look) => look.dark === dark && look.ground === ground)?.svg ?? drawn(dark, ground);
}

/** The menu of the ways a diagram leaves as an image, the same in the page and in its window. */
export function exportMenu(
  under: HTMLElement | number,
  exported: Exported,
  words: Words,
  { done, failed, closed }: Hears,
): HTMLElement {
  const { dark, images } = exported;
  const drawn = drawnAhead(exported);
  // Trying again is of no use where there is nothing to draw, so it is told apart.
  const taking = async (drawing: Promise<string>, take: (svg: string) => Promise<void>) => {
    const svg = await drawing.catch(() => null);
    if (svg === null) return failed(words.notDrawn);
    await take(svg).catch(() => failed(words.notExported));
  };
  const save = (way: WayName) => {
    const { kind, dark: inDark, ground } = WAYS[way];
    void taking(drawn(inDark, ground), async (svg) => {
      if (await images.save(kind, svg)) done(words.exported);
    });
  };
  // A copy is pasted wherever, so it keeps the ground of the theme it was copied in.
  const copy = () =>
    void taking(drawn(dark, true), async (svg) => {
      await images.copy(svg);
      done(words.copiedImage);
    });
  const ways = (Object.keys(WAYS) as WayName[]).map((way) => ({
    label: words[way],
    pick: () => save(way),
  }));
  const choices = [...ways, { label: words.copyImage, apart: true, pick: copy }];
  return menu(under, words.export, choices, closed);
}
