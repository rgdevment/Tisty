import { addressOf, labelsIn, SVG, svgOf } from "./blockPicture";
import { inert } from "./inert";
import { pixelsOf } from "./painting";

export interface Span {
  readonly label: number;
  readonly from: number;
  readonly to: number;
}

export interface Box {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

const SCALE = 2;
const MOST_SIDE = 8_192;
const MOST_AREA = 4_000_000;
const MOST_AROUND = 48;
const LEVELS = 8;
const APART = 36;
export const AT_ONCE = LEVELS ** 3 - 1;
const MOST_CUTS = AT_ONCE * 8;
const SOLID = 128;
// Two words that touch share a pixel of a colour between theirs, which may not pass for a third word's.
const OFF = 3;

const HIDDEN: Record<string, string> = {
  visibility: "hidden",
  opacity: "1",
  filter: "none",
  mask: "none",
  "clip-path": "none",
  "mix-blend-mode": "normal",
  animation: "none",
  transition: "none",
};

export const colourOf = (nth: number): readonly [number, number, number] => [
  (nth % LEVELS) * APART,
  (Math.floor(nth / LEVELS) % LEVELS) * APART,
  Math.floor(nth / LEVELS ** 2) * APART,
];

const nthOf = (red: number, green: number, blue: number): number => {
  const [low, middle, high] = [red, green, blue].map((one) => {
    const level = Math.round(one / APART);
    return level < LEVELS && Math.abs(one - level * APART) <= OFF ? level : Number.NaN;
  });
  return low + middle * LEVELS + high * LEVELS ** 2;
};

const textsIn = (label: Element | undefined): Text[] => {
  if (!label) return [];
  const walker = label.ownerDocument.createTreeWalker(label, NodeFilter.SHOW_TEXT);
  const all: Text[] = [];
  while (walker.nextNode()) all.push(walker.currentNode as Text);
  return all;
};

type Cut = Span & { readonly span: number };

// A word may be cut between two pieces of text, each of which lies on its own.
const cutsOf = (labels: readonly Element[], spans: readonly Span[]): Cut[] =>
  spans.flatMap(({ label, from, to }, span) => {
    let before = 0;
    return textsIn(labels[label]).flatMap(({ data }) => {
      const start = Math.max(from, before);
      before += data.length;
      const end = Math.min(to, before);
      return start < end ? [{ span, label, from: start, to: end }] : [];
    });
  });

const worn = (one: Element, rules: Record<string, string>) => {
  for (const [name, value] of Object.entries(rules))
    (one as SVGElement).style?.setProperty(name, value, "important");
};

const coloured = (label: Element | undefined, { from, to }: Span, nth: number) => {
  let before = 0;
  for (const text of textsIn(label)) {
    const start = from - before;
    before += text.data.length;
    if (start < 0 || to > before) continue;
    const word = text.splitText(start);
    word.splitText(to - from);
    const holder = text.ownerDocument.createElementNS(SVG, "tspan");
    word.replaceWith(holder);
    holder.append(word);
    // The lines over and under it are as wide and as tall as the text, whatever its letters.
    worn(holder, {
      ...HIDDEN,
      visibility: "visible",
      fill: `rgb(${colourOf(nth).join(" ")})`,
      "fill-opacity": "1",
      stroke: "none",
      "alignment-baseline": "inherit",
      "text-decoration": "underline overline",
      "text-underline-offset": "0.15em",
    });
    return;
  }
};

type Room = Box & { readonly wide: number; readonly tall: number };

// A word by the edge of the drawing has its lines past it, so the drawing is laid out with some room around.
const roomFor = ({ x, y, width, height }: Box): Room => {
  const around = Math.min(MOST_AROUND, Math.max(width, height) / 4);
  const room = {
    x: x - around,
    y: y - around,
    width: width + 2 * around,
    height: height + 2 * around,
  };
  const scale = Math.min(
    SCALE,
    MOST_SIDE / Math.max(room.width, room.height),
    Math.sqrt(MOST_AREA / (room.width * room.height)),
  );
  return { ...room, wide: Math.ceil(room.width * scale), tall: Math.ceil(room.height * scale) };
};

const probe = (svg: string, cuts: readonly Cut[], room: Room): string => {
  const root = svgOf(addressOf(svg));
  const labels = labelsIn(root);
  for (const one of [root, ...root.querySelectorAll("*")]) worn(one, HIDDEN);
  worn(root, { width: `${room.wide}px`, height: `${room.tall}px`, "max-width": "none" });
  root.setAttribute("width", String(room.wide));
  root.setAttribute("height", String(room.tall));
  root.setAttribute("viewBox", [room.x, room.y, room.width, room.height].join(" "));
  root.setAttribute("preserveAspectRatio", "none");
  cuts.forEach((cut, at) => {
    coloured(labels[cut.label], cut, at + 1);
  });
  return new XMLSerializer().serializeToString(root);
};

type Edges = { left: number; top: number; right: number; bottom: number };

const edgesIn = (pixels: Uint8ClampedArray, width: number): Map<number, Edges> => {
  const all = new Map<number, Edges>();
  for (let at = 0; at < pixels.length; at += 4) {
    if (pixels[at + 3] < SOLID) continue;
    const nth = nthOf(pixels[at], pixels[at + 1], pixels[at + 2]);
    const left = (at / 4) % width;
    const top = Math.floor(at / 4 / width);
    const known = all.get(nth);
    if (!known) all.set(nth, { left, top, right: left + 1, bottom: top + 1 });
    else {
      known.left = Math.min(known.left, left);
      known.right = Math.max(known.right, left + 1);
      known.bottom = top + 1;
    }
  }
  return all;
};

/**
 * Where each span of a drawing's words lies, in the drawing's own lengths, or null when that cannot be told.
 * It is read off an image of the drawing in which each word has a colour of its own, so nothing of it ever
 * lives in a page.
 */
export const placesOf = async (
  address: string,
  viewBox: Box,
  spans: readonly Span[],
): Promise<readonly (readonly Box[])[] | null> => {
  const said = svgOf(address);
  if (said.querySelector("foreignObject")) return null;
  const clean = inert(new XMLSerializer().serializeToString(said));
  const cuts = cutsOf(labelsIn(svgOf(addressOf(clean))), spans);
  if (cuts.length > MOST_CUTS) return null;
  const room = roomFor(viewBox);
  const { wide, tall } = room;
  const places: Box[][] = spans.map(() => []);
  for (let from = 0; from < cuts.length; from += AT_ONCE) {
    const now = cuts.slice(from, from + AT_ONCE);
    const edges = edgesIn(await pixelsOf(probe(clean, now, room), wide, tall), wide);
    now.forEach(({ span }, at) => {
      const one = edges.get(at + 1);
      if (!one) return;
      places[span].push({
        x: room.x + (one.left / wide) * room.width,
        y: room.y + (one.top / tall) * room.height,
        width: ((one.right - one.left) / wide) * room.width,
        height: ((one.bottom - one.top) / tall) * room.height,
      });
    });
  }
  return places.every((boxes) => boxes.length > 0) ? places : null;
};
