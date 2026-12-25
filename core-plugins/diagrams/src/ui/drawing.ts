import { isDrawable } from "../core/drawable.ts";
import { stepsBroken } from "../core/journey.ts";
import { mermaidSettings } from "../core/mermaid-settings.ts";
import { readable } from "../core/readable.ts";
import { PALETTES, pictureOf, svgOf } from "./studio/read";

/** Draws a diagram as SVG in the look asked, or gives null for words that draw none, or once `still` says nobody waits for it. */
export type Draw = (source: string, dark: boolean, still?: () => boolean) => Promise<string | null>;
type DrawWithMermaid = (source: string, named: string, settings: object) => Promise<string>;

// How many pixels an em of the words is in each drawing.
const OWN_WORDS = 13;
export const MERMAID_WORDS = 16;
const KEPT_AT_MOST = 64;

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

interface Kept {
  readonly named: string;
  readonly svg: string;
}

/** The last drawings made, each handed out under a name of its own: two in one page would share their markers. */
function drawings(nameNext: () => string) {
  const kept = new Map<string, Kept>();
  return {
    again(key: string): string | null {
      const one = kept.get(key);
      if (!one) return null;
      kept.delete(key);
      kept.set(key, one);
      return one.svg.split(one.named).join(nameNext());
    },
    keep(key: string, one: Kept) {
      kept.set(key, one);
      const [oldest] = kept.keys();
      if (kept.size > KEPT_AT_MOST && oldest !== undefined) kept.delete(oldest);
    },
  };
}

/** A drawer that does one drawing at a time, since Mermaid keeps a single configuration. */
export function drawer(drawWithMermaid: DrawWithMermaid): Draw {
  let made = 0;
  let turns: Promise<unknown> = Promise.resolve();
  const nameNext = () => {
    made += 1;
    return `diagram-${made}`;
  };
  const { again, keep } = drawings(nameNext);

  const draw = async (source: string, dark: boolean, named: string) => {
    const own = drawnByHand(source, dark, named);
    if (own) return own;
    const settings = mermaidSettings(dark, fontNow());
    return readable(await drawWithMermaid(stepsBroken(source), named, settings), MERMAID_WORDS);
  };

  return (source, dark, still = () => true) => {
    if (!isDrawable(source)) return Promise.resolve(null);
    const key = JSON.stringify([dark, fontNow(), source]);
    const ready = again(key);
    if (ready) return Promise.resolve(ready);
    const drawn = async () => {
      const meanwhile = again(key);
      if (meanwhile) return meanwhile;
      if (!still()) return null;
      const named = nameNext();
      const svg = await draw(source, dark, named);
      // Renamed later, one that says its own name in its words would have them changed.
      if (!source.includes(named)) keep(key, { named, svg });
      return svg;
    };
    const turn = turns.then(drawn).catch(() => null);
    turns = turn;
    return turn;
  };
}
