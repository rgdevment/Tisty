import { addressOf, labelsIn, SVG, svgOf } from "./blockPicture";
import { inert } from "./inert";

/** A word found in a drawing: which of its labels says it, and from where to where. */
export interface Spot {
  readonly label: number;
  readonly from: number;
  readonly to: number;
  readonly here: boolean;
}

export interface Marks {
  /** A drawing as large as the one it marks, with nothing in it but the words found over their colour. */
  readonly svg: string;
  readonly viewBox: string;
  /** Where the word the person is at lies, in shares of the drawing. */
  readonly here: Box | null;
}

export interface Box {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

export const FOUND = "255 214 10";
export const HERE = "255 149 0";
export const FOUND_OVER = 0.45;
export const HERE_OVER = 0.8;
export const HERE_INK = "#1d1d1f";

const LABELS = ":is(text,text *,foreignObject,foreignObject *)";
const RULES = [
  "[data-ink] *{visibility:hidden!important}",
  `[data-ink] ${LABELS}{visibility:visible!important}`,
  `[data-ink="here"] ${LABELS}{fill:${HERE_INK}!important;color:${HERE_INK}!important}`,
].join("");

// Sealed from the page and with no script, so the rules of a drawing reach nothing but the drawing.
let room: HTMLIFrameElement | null = null;
const laid = new Map<string, SVGSVGElement>();

export const forgetDrawnWords = () => {
  laid.clear();
  room?.remove();
  room = null;
};

const roomNow = (): Document | null => {
  if (!room?.isConnected) {
    forgetDrawnWords();
    room = document.createElement("iframe");
    room.setAttribute("sandbox", "allow-same-origin");
    room.setAttribute("aria-hidden", "true");
    room.tabIndex = -1;
    room.inert = true;
    room.style.cssText =
      "position:fixed;left:0;top:0;width:1000px;height:1000px;border:0;opacity:0;pointer-events:none;z-index:-1";
    document.body.append(room);
  }
  return room.contentDocument;
};

const laidOut = (address: string): SVGSVGElement | null => {
  const known = laid.get(address);
  if (known?.isConnected) return known;
  const said = svgOf(address);
  // Its HTML would come alive here, and cleaning takes it out with the words it says.
  if (said.querySelector("foreignObject")) return null;
  const page = roomNow();
  if (!page?.body) return null;
  const clean = svgOf(addressOf(inert(new XMLSerializer().serializeToString(said))));
  const root = page.importNode(clean, true) as unknown as SVGSVGElement;
  page.body.append(root);
  laid.set(address, root);
  return root;
};

const boxOf = (node: Text, from: number, to: number): DOMRect | undefined => {
  const range = node.ownerDocument.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  const box = range.getBoundingClientRect?.();
  return box?.width && box.height ? box : undefined;
};

const BESIDE = 1;
const within = (from: number, to: number, start: number, end: number) =>
  from >= start - BESIDE && to <= end + BESIDE;

// WebKit tells a part of a text where it lies across, and puts it at the top of the drawing.
const partOf = (node: Text, from: number, to: number): Box | undefined => {
  const whole = boxOf(node, 0, node.data.length);
  const part = boxOf(node, from, to);
  if (!whole || !part) return undefined;
  const { x, y, width, height } = part;
  if (!within(x, x + width, whole.left, whole.right)) return whole;
  if (!within(y, y + height, whole.top, whole.bottom))
    return { x, y: whole.y, width, height: whole.height };
  return { x, y, width, height };
};

const boxesOf = (label: Element | undefined, { from, to }: Spot): Box[] => {
  if (!label) return [];
  const walker = label.ownerDocument.createTreeWalker(label, NodeFilter.SHOW_TEXT);
  const boxes: Box[] = [];
  let before = 0;
  for (let node = walker.nextNode() as Text | null; node; node = walker.nextNode() as Text | null) {
    const { length } = node.data;
    const [start, end] = [Math.max(0, from - before), Math.min(length, to - before)];
    before += length;
    const box = start < end ? partOf(node, start, end) : undefined;
    if (box) boxes.push(box);
  }
  return boxes;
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

const backOf = (root: SVGSVGElement | null): DOMMatrix | null => {
  const there = root?.getScreenCTM?.();
  return there && there.a * there.d - there.b * there.c !== 0 ? there.inverse() : null;
};

/** Marks the words where they lie, or nothing when a word of them lies nowhere that can be told. */
export const marksOn = (address: string, spots: readonly Spot[]): Marks | null => {
  const root = laidOut(address);
  const back = backOf(root);
  const viewBox = root?.getAttribute("viewBox")?.trim() ?? "";
  const [x, y, width, height] = viewBox.split(/[\s,]+/).map(Number);
  if (!root || !back || !(width > 0) || !(height > 0)) return null;
  const labels = labelsIn(root);
  const placed = spots.map((spot) => ({
    here: spot.here,
    boxes: boxesOf(labels[spot.label], spot).map((one) => ({
      x: back.a * one.x + back.e,
      y: back.d * one.y + back.f,
      width: back.a * one.width,
      height: back.d * one.height,
    })),
  }));
  if (placed.length === 0 || placed.some(({ boxes }) => boxes.length === 0)) return null;
  const here = placed.filter((one) => one.here).flatMap(({ boxes }) => boxes);
  const at = here.length ? around(here) : null;
  return {
    svg: painted(
      address,
      { x, y, width, height },
      placed.flatMap(({ boxes }) => boxes),
      here,
    ),
    viewBox,
    here: at && {
      x: (at.x - x) / width,
      y: (at.y - y) / height,
      width: at.width / width,
      height: at.height / height,
    },
  };
};
