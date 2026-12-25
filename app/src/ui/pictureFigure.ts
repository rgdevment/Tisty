import type { Picture } from "../plugins/pictures";

/** The figure that takes the place of a block's code with what its plugin drew; `highest` bounds it to a sheet of paper. */
export const pictureFigure = (figure: Element, picture: Picture, highest?: number): HTMLElement => {
  const page = figure.ownerDocument;
  const drawn = page.createElement("figure");
  drawn.className = figure.className.replace(/\bcode\b/, "plugin-block");
  const image = page.createElement("img");
  image.setAttribute("src", `data:image/svg+xml;charset=utf-8,${encodeURIComponent(picture.svg)}`);
  image.setAttribute("alt", picture.title);
  const { letters, whole } = picture;
  const scrolls = highest === undefined && letters !== undefined && !whole;
  const capped = highest !== undefined && letters === undefined;
  if (scrolls) drawn.style.overflowX = "auto";
  image.setAttribute(
    "style",
    `display:block;width:${letters === undefined ? "auto" : `${letters}em`};height:auto;max-width:${scrolls ? "none" : "100%"};max-height:${capped ? `${highest}px` : "none"};object-fit:contain;margin:0 auto;padding:0;border:0;border-radius:0;background:none`,
  );
  drawn.append(image);
  figure.replaceWith(drawn);
  return drawn;
};
