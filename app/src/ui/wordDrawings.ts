import { asCode, drawing, sourceOf } from "tisty-editor/read";
import type { OpenPlugin } from "../api/pluginOpened";
import { docDrawn } from "../core";
import { PLUGINS } from "../featureFlags";
import { languageOf } from "../plugins/blocks";
import { meantDrawn, tistyDrawsIn } from "../plugins/handed";
import { type LentPages, lentAnywhere } from "../plugins/lending";
import {
  type BlockSource,
  blockPictures,
  pages as drawersOf,
  type Picture,
  pictureKey,
} from "../plugins/pictures";

/** A block as Word shows it, with its language only when a plugin drew it. */
export type Drawing = { readonly language?: string; readonly source: string; readonly png: string };

/** What Word shows drawn, and how many blocks go as their code though somebody was to draw them. */
export type Drawings = { readonly drawings: Drawing[]; readonly notDrawn: number };

export type Raster = (svg: string) => Promise<string | null>;

// Twice the size the page shows, so Word's zoom does not blur the lines; the file says it at its real size.
const SCALE = 2;
const WIDE = 800;
const TALL = 600;

export const drawnKey = (source: string): string => source.replace(/\r/g, "").trimEnd();

export const sized = (svg: string): string | null => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  const root = read.documentElement;
  if (root.nodeName !== "svg") return null;
  const box = (root.getAttribute("viewBox") ?? "").split(/[\s,]+/).map(Number);
  root.setAttribute("width", String(box[2] > 0 ? box[2] : WIDE));
  root.setAttribute("height", String(box[3] > 0 ? box[3] : TALL));
  root.removeAttribute("style");
  return new XMLSerializer().serializeToString(root);
};

const shotOf: Raster = (fitted) =>
  new Promise((done) => {
    const shot = new Image();
    shot.onerror = () => done(null);
    shot.onload = () => {
      const canvas = document.createElement("canvas");
      canvas.width = Math.ceil((shot.naturalWidth || WIDE) * SCALE);
      canvas.height = Math.ceil((shot.naturalHeight || TALL) * SCALE);
      const pen = canvas.getContext("2d");
      if (!pen) return done(null);
      pen.fillStyle = "#ffffff";
      pen.fillRect(0, 0, canvas.width, canvas.height);
      pen.drawImage(shot, 0, 0, canvas.width, canvas.height);
      try {
        done(canvas.toDataURL("image/png").split(",")[1] || null);
      } catch {
        done(null);
      }
    };
    shot.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(fitted)}`;
  });

export const rastered: Raster = async (svg) => {
  const fitted = sized(svg);
  return fitted ? shotOf(fitted) : null;
};

type Ways = {
  readonly drawn?: (body: string) => Promise<string>;
  readonly draw?: (source: string) => Promise<string | null>;
  readonly raster?: Raster;
  readonly pictures?: (
    asked: readonly BlockSource[],
    width: number,
    plugins: readonly OpenPlugin[],
  ) => Promise<ReadonlyMap<string, Picture>>;
  /** A plugin's drawing, which already says its size. */
  readonly shot?: Raster;
  readonly lent?: LentPages;
  readonly file?: string;
};

// The room between the margins of the page `to_word` writes, in pixels.
const ACROSS = 576;

const fencedOn = (page: Document): BlockSource[] =>
  Array.from(page.querySelectorAll("figure.code > pre > code")).flatMap((code) => {
    const language = languageOf(code);
    const source = code.textContent ?? "";
    return language && source.trim() ? [{ language, source }] : [];
  });

export const drawingsForWord = async (
  bodies: readonly string[],
  {
    drawn = docDrawn,
    draw = (source) => drawing(source, false),
    raster = rastered,
    pictures = PLUGINS ? blockPictures : undefined,
    shot = shotOf,
    lent = [],
    file,
  }: Ways = {},
): Promise<Drawings> => {
  const out: Drawing[] = [];
  const own = tistyDrawsIn(file);
  let notDrawn = 0;
  const seen = new Set<string>();
  const fenced: BlockSource[] = [];
  const lenders = new Set<OpenPlugin>();
  for (const [at, body] of bodies.entries()) {
    const html = await drawn(body).catch(() => "");
    const page = new DOMParser().parseFromString(html, "text/html");
    if (!own) asCode(page);
    for (const figure of page.querySelectorAll("figure.diagram")) {
      const source = drawnKey(sourceOf(figure));
      if (!source || seen.has(source)) continue;
      seen.add(source);
      const svg = await draw(source).catch(() => null);
      const png = svg ? await raster(svg).catch(() => null) : null;
      if (png) out.push({ source, png });
      else notDrawn += 1;
    }
    if (!pictures) continue;
    const to = lent[at] ?? lentAnywhere();
    const drawers = drawersOf(to);
    fenced.push(...fencedOn(page).filter(({ language }) => meantDrawn(language, drawers)));
    for (const one of to) lenders.add(one);
  }
  if (!pictures || !fenced.length) return { drawings: out, notDrawn };
  const found = await pictures(fenced, ACROSS, [...lenders]).catch(
    () => new Map<string, Picture>(),
  );
  for (const { language, source } of new Map(
    fenced.map((one) => [pictureKey(one), one]),
  ).values()) {
    const picture = found.get(pictureKey({ language, source }));
    const png = picture ? await shot(picture.svg).catch(() => null) : null;
    if (png) out.push({ language, source: drawnKey(source), png });
    else notDrawn += 1;
  }
  return { drawings: out, notDrawn };
};
