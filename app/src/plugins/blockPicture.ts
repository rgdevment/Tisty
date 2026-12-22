import type { Picture } from "./pictures";

const DRAWING = "data:image/svg+xml;charset=utf-8,";
const SVG = "http://www.w3.org/2000/svg";
const LABELS = "text, foreignObject";
const SHORTEST = 40;

export const addressOf = (svg: string): string => `${DRAWING}${encodeURIComponent(svg)}`;

export const wordsIn = (address: string): readonly string[] => {
  const svg = decodeURIComponent(address.slice(DRAWING.length));
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  return Array.from(read.querySelectorAll(LABELS))
    .filter((one) => one.localName !== "text" || !one.matches("switch > foreignObject ~ *"))
    .map((one) => one.textContent ?? "");
};

const ratioOf = (svg: string): string => {
  const root = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
  const [width, height] = ["width", "height"].map((side) => Number(root.getAttribute(side)));
  return width > 0 && height > 0 ? `${width} / ${height}` : "auto";
};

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

export interface Shown {
  readonly host: HTMLElement;
  put(picture: Picture): Promise<void>;
  /** The words of a block nothing has drawn. */
  code(source: string): void;
}

/** Where a block's picture lies. The page never finds its image, which is no picture of the document's. */
export const shownIn = (page: Document, title: string): Shown => {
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
    async put({ svg, letters, whole, above }) {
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
      const most = letters === undefined || whole ? "100%" : "none";
      image.style.cssText = `display:block;margin:0 auto;width:${wide};max-width:${most};height:auto;aspect-ratio:${ratioOf(svg)};cursor:zoom-in;user-select:none`;
      scroller.append(image);
      // The last picture stands until the next can take its place at once.
      if (root.firstChild) await image.decode?.().catch(() => {});
      if (mine === latest) lay(scroller);
    },
    code(source) {
      latest += 1;
      const pre = page.createElement("pre");
      pre.style.cssText =
        "margin:0;padding:12px 14px;overflow-x:auto;font-size:0.88em;line-height:1.55";
      pre.textContent = source;
      lay(pre);
    },
  };
};
