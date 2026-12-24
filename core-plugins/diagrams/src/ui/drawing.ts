import { isDrawable } from "../core/drawable.ts";
import { mermaidSettings } from "../core/mermaid-settings.ts";
import { readable } from "../core/readable.ts";
import { PALETTES, pictureOf, svgOf } from "./studio/read";

/** Draws a diagram as SVG in the look asked, or gives null for words that draw none. */
export type Draw = (source: string, dark: boolean) => Promise<string | null>;
type DrawWithMermaid = (source: string, named: string, settings: object) => Promise<string>;

// How many pixels an em of the words is in each drawing.
const OWN_WORDS = 13;
export const MERMAID_WORDS = 16;

export const fontNow = () => getComputedStyle(document.body).fontFamily || "sans-serif";

// The kinds it lets you work on by hand are drawn as its window draws them, with their places and their margin. One it
// cannot draw goes to Mermaid, as any other kind.
function drawnByHand(source: string, dark: boolean, named: string): string | null {
  try {
    const picture = pictureOf(source);
    if (!picture) return null;
    const svg = svgOf(picture, PALETTES[dark ? "dark" : "light"], null, fontNow(), `${named}-`);
    return readable(svg.replace(/^<svg\b/, '<svg data-margined=""'), OWN_WORDS);
  } catch {
    return null;
  }
}

/** A drawer that does one drawing at a time, since Mermaid keeps a single configuration. */
export function drawer(drawWithMermaid: DrawWithMermaid): Draw {
  let made = 0;
  let turns: Promise<unknown> = Promise.resolve();

  const draw = async (source: string, dark: boolean): Promise<string> => {
    made += 1;
    const named = `diagram-${made}`;
    const own = drawnByHand(source, dark, named);
    if (own) return own;
    const settings = mermaidSettings(dark, fontNow());
    return readable(await drawWithMermaid(source, named, settings), MERMAID_WORDS);
  };

  return (source, dark) => {
    if (!isDrawable(source)) return Promise.resolve(null);
    const turn = turns.then(() => draw(source, dark)).catch(() => null);
    turns = turn;
    return turn;
  };
}
