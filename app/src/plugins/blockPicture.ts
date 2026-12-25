import type { Marks } from "./drawnWords";
import type { Picture } from "./pictures";

const DRAWING = "data:image/svg+xml;charset=utf-8,";
export const SVG = "http://www.w3.org/2000/svg";
const LABELS = "text, foreignObject";
const SHORTEST = 40;

export const addressOf = (svg: string): string => `${DRAWING}${encodeURIComponent(svg)}`;

const rootOf = (svg: string): Element =>
  new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;

export const svgOf = (address: string): Element =>
  rootOf(decodeURIComponent(address.slice(DRAWING.length)));

export const labelsIn = (root: Element): readonly Element[] =>
  Array.from(root.querySelectorAll(LABELS)).filter(
    (one) => one.localName !== "text" || !one.matches("switch > foreignObject ~ *"),
  );

export const wordsIn = (address: string): readonly string[] =>
  labelsIn(svgOf(address)).map((one) => one.textContent ?? "");

const sidesOf = (svg: string): readonly [width: number, height: number] | null => {
  const root = rootOf(svg);
  const [width, height] = ["width", "height"].map((side) => Number(root.getAttribute(side)));
  return width > 0 && height > 0 ? [width, height] : null;
};

const ratioOf = (svg: string): string => sidesOf(svg)?.join(" / ") ?? "auto";

const most = ({ letters, whole }: Picture) => (letters === undefined || whole ? "100%" : "none");

// It is looked at large over white, so one drawn for the dark brings its sheet under it.
export const grounded = (svg: string, ground: string): string => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  const root = read.documentElement;
  const [x, y, width, height] = (root.getAttribute("viewBox") ?? "").trim().split(/[\s,]+/);
  if (!height || !ground) return svg;
  const under = read.createElementNS(SVG, "rect");
  for (const [name, value] of Object.entries({ x, y, width, height, fill: ground }))
    under.setAttribute(name, value);
  root.prepend(under);
  return new XMLSerializer().serializeToString(read);
};

// The page lets a drawing with a margin of its own reach into the sheet's, and needs its width to know how far.
const widthSaid = (host: HTMLElement, wide: string | false) => {
  const style = host.parentElement?.style;
  if (wide) style?.setProperty("--drawing-wide", wide);
  else style?.removeProperty("--drawing-wide");
};

export interface Shown {
  readonly host: HTMLElement;
  /** How far a drawing wider than the page is scrolled. */
  across: number;
  put(picture: Picture): Promise<void>;
  /** The words of a block nothing has drawn. */
  code(source: string): void;
}

/** Where a block's picture lies. The page never finds its image, which is no picture of the document's. */
export const shownIn = (page: Document, title: string, scrolled = () => {}): Shown => {
  const host = page.createElement("div");
  host.className = "plugin-block-picture";
  host.style.cssText = `display:block;min-height:${SHORTEST}px`;
  host.tabIndex = 0;
  host.setAttribute("role", "group");
  host.setAttribute("aria-label", title);
  const root = host.attachShadow({ mode: "open" });
  let latest = 0;
  const lay = (one: HTMLElement) => root.replaceChildren(one);
  return {
    host,
    get across() {
      return root.firstElementChild?.scrollLeft ?? 0;
    },
    set across(now) {
      if (root.firstElementChild) root.firstElementChild.scrollLeft = now;
    },
    async put(picture) {
      const { svg, letters, above } = picture;
      latest += 1;
      const mine = latest;
      const scroller = page.createElement("div");
      scroller.style.cssText = `overflow-x:auto;overflow-y:hidden;scrollbar-width:thin;padding-top:${above ?? 0}px`;
      const image = page.createElement("img");
      const address = addressOf(svg);
      image.src = address;
      image.alt = wordsIn(address)
        .map((one) => one.trim())
        .filter(Boolean)
        .join(", ");
      image.draggable = false;
      const wide = letters === undefined ? "auto" : `${letters}em`;
      image.style.cssText = `display:block;margin:0 auto;width:${wide};max-width:${most(picture)};height:auto;aspect-ratio:${ratioOf(svg)};cursor:zoom-in;user-select:none`;
      scroller.append(image);
      scroller.addEventListener("scroll", scrolled);
      // The last picture stands until the next can take its place at once.
      if (root.firstChild) await image.decode?.().catch(() => {});
      if (mine !== latest) return;
      lay(scroller);
      widthSaid(host, letters !== undefined && rootOf(svg).hasAttribute("data-margined") && wide);
      scrolled();
    },
    code(source) {
      latest += 1;
      const pre = page.createElement("pre");
      pre.style.cssText =
        "margin:0;padding:12px 14px;overflow-x:auto;font-size:0.88em;line-height:1.55";
      pre.textContent = source;
      lay(pre);
      widthSaid(host, false);
    },
  };
};

export interface Layer {
  /** Whether the marks fit the drawing that stands there. */
  show(marks: Marks, over: Picture): boolean;
  /** Scrolls the drawing back to its start, and tells whether the word the person is at shows there. */
  sees(): boolean;
  reveal(): void;
  across: number;
  remove(): void;
}

const viewBoxOf = (svg: string) => rootOf(svg).getAttribute("viewBox")?.trim();

/** Marks laid over a block, on its picture or on its own frame, that take no press and are not printed. */
export const layerOver = (page: Document, drawn: HTMLElement): Layer => {
  const host = page.createElement("div");
  host.className = "plugin-block-marks";
  host.setAttribute("aria-hidden", "true");
  host.style.cssText = "position:absolute;inset:0;overflow:hidden;pointer-events:none;z-index:1";
  const root = host.attachShadow({ mode: "open" });
  const rules = page.createElement("style");
  rules.textContent = "@media print{div{display:none}}";
  const scroller = page.createElement("div");
  const sheet = page.createElement("div");
  const word = page.createElement("div");
  sheet.append(word);
  scroller.append(sheet);
  root.append(rules, scroller);
  let image: HTMLImageElement | null = null;
  const put = (svg: string) => {
    const address = addressOf(svg);
    if (image?.src === address) return;
    const was = image;
    const next = page.createElement("img");
    image = next;
    next.alt = "";
    next.src = address;
    next.style.cssText = "position:absolute;inset:0;width:100%;height:100%";
    sheet.append(next);
    // The last marks stand until the next can take their place at once.
    void Promise.resolve(next.decode?.())
      .catch(() => {})
      .then(() => was?.remove());
  };
  return {
    show({ svg, viewBox, here }, over) {
      const sides = sidesOf(over.svg);
      if (!sides || viewBoxOf(over.svg) !== viewBox) return false;
      const wide = over.letters === undefined ? `${sides[0]}px` : `${over.letters}em`;
      scroller.style.cssText = `overflow:hidden;padding-top:${over.above ?? 0}px`;
      sheet.style.cssText = `position:relative;margin:0 auto;width:${wide};max-width:${most(over)};aspect-ratio:${sides.join(" / ")}`;
      const { x, y, width, height } = here ?? { x: 0, y: 0, width: 0, height: 0 };
      word.style.cssText = `position:absolute;left:${x * 100}%;top:${y * 100}%;width:${width * 100}%;height:${height * 100}%`;
      put(svg);
      if (!host.isConnected) drawn.append(host);
      return true;
    },
    sees() {
      scroller.scrollLeft = 0;
      const at = word.getBoundingClientRect();
      const { left, right } = scroller.getBoundingClientRect();
      return at.left >= left && at.right <= right;
    },
    reveal: () => word.scrollIntoView({ block: "center", inline: "nearest" }),
    get across() {
      return scroller.scrollLeft;
    },
    set across(now) {
      scroller.scrollLeft = now;
    },
    remove: () => host.remove(),
  };
};
