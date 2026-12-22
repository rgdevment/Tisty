import { SVG, svgOf } from "./blockPicture";
import { type Box, placesOf, type Span } from "./wordPlaces";

/** A word found in a drawing: which of its labels says it, and from where to where. */
export interface Spot extends Span {
  readonly here: boolean;
}

export interface Marks {
  /** A drawing as large as the one it marks, with nothing in it but the words found over their colour. */
  readonly svg: string;
  readonly viewBox: string;
  /** Where the word the person is at lies, in shares of the drawing. */
  readonly here: Box | null;
}

export const FOUND = "255 214 10";
export const HERE = "255 149 0";
export const FOUND_OVER = 0.45;
export const HERE_OVER = 0.8;
export const HERE_INK = "#1d1d1f";

const LABELS = ":is(text,text *,foreignObject,foreignObject *)";
const RULES = [
  "[data-ink] *{visibility:hidden!important;clip-path:none!important}",
  `[data-ink] ${LABELS}{visibility:visible!important}`,
  `[data-ink="here"] ${LABELS}{fill:${HERE_INK}!important;color:${HERE_INK}!important}`,
].join("");

type Places = readonly (readonly Box[])[] | null;

const known = new Map<string, { readonly key: string; readonly places: Places }>();
let turn: Promise<unknown> = Promise.resolve();

export const forgetDrawnWords = () => known.clear();

// One drawing at a time, so what the person typed over meanwhile is never looked for.
const placed = (
  address: string,
  viewBox: Box,
  spots: readonly Spot[],
  wanted: () => boolean,
): Promise<Places> | Places => {
  const key = spots.map(({ label, from, to }) => `${label}:${from}:${to}`).join();
  const last = known.get(address);
  if (last?.key === key) return last.places;
  const mine = turn.then(async () => {
    if (!wanted()) return null;
    const places = await placesOf(address, viewBox, spots).catch(() => null);
    if (wanted()) known.set(address, { key, places });
    return places;
  });
  turn = mine;
  return mine;
};

const around = (boxes: readonly Box[]): Box => {
  const x = Math.min(...boxes.map((one) => one.x));
  const y = Math.min(...boxes.map((one) => one.y));
  return {
    x,
    y,
    width: Math.max(...boxes.map((one) => one.x + one.width)) - x,
    height: Math.max(...boxes.map((one) => one.y + one.height)) - y,
  };
};

const pathOf = (boxes: readonly Box[]) =>
  boxes.map(({ x, y, width, height }) => `M${x} ${y}h${width}v${height}h${-width}z`).join("");

const made = (page: Document, name: string, says: Record<string, string>, ...inside: Node[]) => {
  const one = page.createElementNS(SVG, name);
  for (const [key, value] of Object.entries(says)) one.setAttribute(key, value);
  one.append(...inside);
  return one;
};

const painted = (address: string, viewBox: Box, all: readonly Box[], here: readonly Box[]) => {
  const source = svgOf(address);
  const page = source.ownerDocument;
  const sides = (one: Box) => ({
    x: String(one.x),
    y: String(one.y),
    width: String(one.width),
    height: String(one.height),
  });
  const over = (ink: string, boxes: readonly Box[], colour: string, opacity: number) => {
    if (boxes.length === 0) return [];
    const own = source.cloneNode(true) as SVGSVGElement;
    for (const side of ["width", "height", "max-width"]) own.style?.removeProperty(side);
    for (const [key, value] of Object.entries(sides(viewBox))) own.setAttribute(key, value);
    const d = pathOf(boxes);
    const id = `tisty-${ink}`;
    return [
      made(page, "path", { d, style: `fill:rgb(${colour} / ${opacity})!important;stroke:none` }),
      made(page, "clipPath", { id }, made(page, "path", { d })),
      made(page, "g", { "data-ink": ink, "clip-path": `url(#${id})` }, own),
    ];
  };
  const rules = made(page, "style", {});
  rules.textContent = RULES;
  const says: Record<string, string> = {
    viewBox: Object.values(sides(viewBox)).join(" "),
    width: source.getAttribute("width") ?? String(viewBox.width),
    height: source.getAttribute("height") ?? String(viewBox.height),
  };
  const ratio = source.getAttribute("preserveAspectRatio");
  if (ratio) says.preserveAspectRatio = ratio;
  const root = made(
    page,
    "svg",
    says,
    rules,
    ...over("found", all, FOUND, FOUND_OVER),
    ...over("here", here, HERE, HERE_OVER),
  );
  return new XMLSerializer().serializeToString(root);
};

const viewBoxOf = (address: string): readonly [said: string, box: Box] | null => {
  const said = svgOf(address).getAttribute("viewBox")?.trim() ?? "";
  const [x, y, width, height] = said.split(/[\s,]+/).map(Number);
  const told = [x, y, width, height].every(Number.isFinite) && width > 0 && height > 0;
  return told ? [said, { x, y, width, height }] : null;
};

/** Marks the words where they lie, or nothing when a word of them lies nowhere that can be told. */
export const marksOn = async (
  address: string,
  spots: readonly Spot[],
  wanted = () => true,
): Promise<Marks | null> => {
  const [viewBox, box] = viewBoxOf(address) ?? [];
  if (!viewBox || !box || spots.length === 0) return null;
  const places = await placed(address, box, spots, wanted);
  if (!places) return null;
  const here = places.filter((_, at) => spots[at].here).flat();
  const at = here.length ? around(here) : null;
  return {
    svg: painted(address, box, places.flat(), here),
    viewBox,
    here: at && {
      x: (at.x - box.x) / box.width,
      y: (at.y - box.y) / box.height,
      width: at.width / box.width,
      height: at.height / box.height,
    },
  };
};
