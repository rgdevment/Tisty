import { coloredAll, drawing, asCode as fencesAsCode } from "tisty-sheet";
import { flattened } from "./flattening";

/** A document's HTML as it travels, and how many of its diagrams could not be drawn, which the person is told. */
export type Finished = { readonly html: string; readonly notDrawn: number };

type Draw = (source: string, dark: boolean) => Promise<string | null>;

export type Fenced = (block: {
  readonly language: string;
  readonly source: string;
}) => { readonly light: string; readonly dark: string } | null | undefined;

// The set is heavy, so it comes only for a page that names an icon, as it does for the window.
const iconsIn = async (page: Document) => {
  const named = [...page.querySelectorAll<HTMLElement>("span.ico[data-ico]")];
  if (!named.length) return;
  const { markup } = await import("tisty-sheet/glyphs");
  for (const one of named) {
    const drawn = markup(one.dataset.ico ?? "");
    if (drawn === null) continue;
    const glyph = page.createElementNS("http://www.w3.org/2000/svg", "svg");
    glyph.setAttribute("viewBox", "0 0 24 24");
    glyph.setAttribute("aria-hidden", "true");
    glyph.setAttribute("fill", "none");
    glyph.setAttribute("stroke", "currentColor");
    glyph.setAttribute("stroke-width", "2");
    glyph.setAttribute("stroke-linecap", "round");
    glyph.setAttribute("stroke-linejoin", "round");
    glyph.innerHTML = drawn;
    for (const solid of glyph.querySelectorAll(".solid")) {
      solid.removeAttribute("class");
      solid.setAttribute("fill", "currentColor");
      solid.setAttribute("stroke", "none");
    }
    one.replaceChildren(glyph);
  }
};

const flat = async (
  source: string,
  dark: boolean,
  prefix: string,
  draw: Draw,
  room: HTMLElement,
) => {
  const drawn = await draw(source, dark);
  return drawn ? flatIn(room, drawn, prefix) : null;
};

const flatIn = (room: HTMLElement, drawn: string, prefix: string) => {
  room.innerHTML = drawn;
  const live = room.querySelector("svg");
  return live ? flattened(live, prefix) : null;
};

const bothLooks = (page: Document, light: string, dark: string) => {
  const held = page.createElement("template");
  held.innerHTML = light + dark;
  // A drawing can hold others, as icons, so only the two at the top are the two looks.
  const [one, other] = held.content.children;
  one.setAttribute("data-theme", "light");
  other.setAttribute("data-theme", "dark");
  return [one, other];
};

const asCode = (page: Document, source: string) => {
  const figure = page.createElement("figure");
  figure.className = "code";
  const pre = page.createElement("pre");
  const code = page.createElement("code");
  code.textContent = source;
  pre.append(code);
  figure.append(pre);
  return figure;
};

// Named after what it draws: with no frame around them, drawings from two documents share a page, and a line reaches the first marker of its name.
const nameOf = (source: string) => {
  let hash = 0x811c9dc5;
  for (const one of source) hash = Math.imul(hash ^ (one.codePointAt(0) ?? 0), 0x01000193);
  return (hash >>> 0).toString(36);
};

const diagramsIn = async (page: Document, draw: Draw) => {
  const figures = [...page.querySelectorAll("figure.diagram")];
  if (!figures.length) return 0;
  // Only in this window's page does a drawing have a style to read, so each is laid out of sight for a moment.
  const room = document.createElement("div");
  room.setAttribute("aria-hidden", "true");
  room.style.cssText = "position:absolute;left:-99999px;top:0;width:1600px;visibility:hidden";
  document.body.append(room);
  let notDrawn = 0;
  try {
    for (const [at, figure] of figures.entries()) {
      const source = figure.querySelector("pre > code")?.textContent ?? "";
      const named = `d${nameOf(source)}-${at}`;
      const light = await flat(source, false, `${named}-l`, draw, room);
      const dark = light && (await flat(source, true, `${named}-d`, draw, room));
      if (!light || !dark) {
        notDrawn += 1;
        figure.replaceWith(asCode(page, source));
        continue;
      }
      figure.replaceChildren(...bothLooks(page, light, dark));
    }
  } finally {
    room.remove();
  }
  return notDrawn;
};

const languageOf = (code: Element) =>
  [...code.classList].find((one) => one.startsWith("language-"))?.slice("language-".length) ?? "";

/** The fences of a page; with `asWords`, its diagrams too, which Tisty leaves for a plugin to draw. */
export const fencesIn = (page: ParentNode, asWords = false) => {
  if (asWords) fencesAsCode(page);
  return [...page.querySelectorAll("figure.code > pre > code[class*='language-']")].map((code) => ({
    figure: code.closest("figure") as Element,
    language: languageOf(code),
    source: code.textContent ?? "",
  }));
};

const apart = () => {
  const held = document.createElement("iframe");
  held.setAttribute("sandbox", "allow-same-origin");
  held.setAttribute("aria-hidden", "true");
  held.style.cssText = "position:absolute;left:-99999px;top:0;width:1600px;visibility:hidden";
  document.body.append(held);
  return held;
};

const fencesDrawn = (page: Document, fenced: Fenced) => {
  const wanted = fencesIn(page).flatMap((one) => {
    const looks = fenced(one);
    return looks === undefined ? [] : [{ ...one, looks }];
  });
  if (!wanted.length) return 0;
  const held = apart();
  let notDrawn = 0;
  try {
    const room = held.contentDocument?.body;
    for (const [at, { figure, language, source, looks }] of wanted.entries()) {
      const named = `b${nameOf(`${language}\n${source}`)}-${at}`;
      const light = room && looks && flatIn(room, looks.light, `${named}-l`);
      const dark = light && flatIn(room, looks.dark, `${named}-d`);
      if (!light || !dark) {
        notDrawn += 1;
        continue;
      }
      const drawn = page.createElement("figure");
      drawn.className = "diagram";
      drawn.append(...bothLooks(page, light, dark));
      figure.replaceWith(drawn);
    }
  } finally {
    held.remove();
  }
  return notDrawn;
};

// Where a plugin draws diagrams, the page brings them as code. What travels may not name a diagram it does not
// carry drawn, so one left as its code says no language.
const undrawnIn = (page: Document) => {
  for (const code of page.querySelectorAll(
    "figure.code > pre > code:is(.language-mermaid, .language-mmd)",
  ))
    code.removeAttribute("class");
};

/** What only a window can do to a document before it travels: colours its code, draws its icons and its diagrams, and leaves nothing to work out. Rust gives it the references in place and looks at the result again before sealing. */
export const finished = async (
  html: string,
  draw: Draw = drawing,
  fenced: Fenced = () => undefined,
  asWords = false,
): Promise<Finished> => {
  const page = new DOMParser().parseFromString("<!doctype html>", "text/html");
  page.body.innerHTML = html;
  if (asWords) fencesAsCode(page);
  await coloredAll(page);
  await iconsIn(page);
  const notDrawn = (await diagramsIn(page, draw)) + fencesDrawn(page, fenced);
  undrawnIn(page);
  return { html: page.body.innerHTML, notDrawn };
};
