import { widgetPage } from "@tisty/contracts/check";
import {
  asCode,
  coloredAll,
  type Design,
  diagrams,
  escaped,
  fontCarried,
  iconed,
  laidIn,
  PRINTED,
  saidKinds,
  sheetFor,
  shell,
  sizeOf,
  TITLED,
  wearDesign,
  writtenAcrossOf,
} from "tisty-editor/read";
import { attached, docDrawn, type Paper } from "../core";
import { PLUGINS } from "../featureFlags";
import { t } from "../locales";
import { languageOf } from "../plugins/blocks";
import { meantDrawn, tistyDrawsIn } from "../plugins/handed";
import { type LentPages, lentAnywhere } from "../plugins/lending";
import { blockPictures, pages as drawersOf, pictureKey, WEB_ACROSS } from "../plugins/pictures";
import { named, pictured } from "../previews";
import { lit } from "./lit";
import { placeSaid } from "./pagePlaces";
import type { Stamp } from "./printing";
import { coverOn, creditOn } from "./stamped";
import task from "./taskpage.css?raw";
import { notWidget, SHORTEST, tall } from "./widgeting";

const KINDS: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  avif: "image/avif",
  bmp: "image/bmp",
  svg: "image/svg+xml",
};

const kindOf = (at: string): string =>
  KINDS[at.split(/[?#]/)[0].split(".").pop()?.toLowerCase() ?? ""] ?? "application/octet-stream";

const coded = (bytes: number[]): string => {
  let said = "";
  for (let at = 0; at < bytes.length; at += 0x8000)
    said += String.fromCodePoint(...bytes.slice(at, at + 0x8000));
  return btoa(said);
};

const worded = (page: Document, said: string): HTMLSpanElement => {
  const one = page.createElement("span");
  one.textContent = said;
  return one;
};

// A page that travels alone carries its pictures inside it, since the files they name stay here.
const carried = (page: Document): Promise<unknown> =>
  Promise.all(
    Array.from(page.querySelectorAll<HTMLImageElement>(".page img[src]")).map(async (img) => {
      // A picture waiting to be scrolled to would never be, in a window nobody sees.
      img.removeAttribute("loading");
      const at = img.getAttribute("src") ?? "";
      if (!at || /^(https?|data):/i.test(at)) return;
      const words = img.getAttribute("alt") || named(at);
      if (!pictured(at)) {
        img.replaceWith(worded(page, words));
        return;
      }
      try {
        img.setAttribute("src", `data:${kindOf(at)};base64,${coded(await attached(at))}`);
      } catch {
        img.replaceWith(worded(page, words));
      }
    }),
  );

const unlinked = (page: Document) => {
  for (const card of page.querySelectorAll<HTMLElement>("a.card[data-doc], a.card[data-task]"))
    card.replaceWith(worded(page, card.textContent ?? ""));
  for (const link of page.querySelectorAll<HTMLAnchorElement>('a[href^="tisty:"]'))
    link.replaceWith(...link.childNodes);
  for (const one of page.querySelectorAll("[data-at]")) one.removeAttribute("data-at");
  page.querySelector("article.page")?.removeAttribute("inert");
};

export type PaperSheet = {
  readonly leaf: Paper;
  readonly landscape?: boolean;
  readonly stamp?: Stamp;
  /** How the first body is seen on screen: where its sheets turn, which folds are open. */
  readonly turns?: readonly string[];
  readonly opened?: readonly string[];
  readonly wide?: readonly string[];
  readonly design?: Design;
  /** The day the document speaks of, as said under its title on screen. */
  readonly dateline?: Dateline;
};

/** The day under a title: in the reader's words, and as `YYYY-MM-DD` for an import to read back. */
export type Dateline = { readonly said: string; readonly day: string };

// Paper turns where the screen's sheets turn and folds what the screen folds, so what is read there is what is printed.
const asSeen = (drawn: string, { turns = [], opened = [], wide = [] }: PaperSheet): string => {
  if (!turns.length && !opened.length && !wide.length) return drawn;
  const held = new DOMParser().parseFromString(`<body>${drawn}</body>`, "text/html").body;
  for (const one of held.children) {
    const at = placeSaid(one) ?? "";
    if (turns.includes(at)) one.classList.add("turned");
    if (wide.includes(at)) one.classList.add("wide");
  }
  for (const fold of held.querySelectorAll("details"))
    if (opened.includes(placeSaid(fold) ?? "")) fold.setAttribute("open", "");
  return held.innerHTML;
};

const CALENDAR =
  '<svg aria-hidden="true" viewBox="0 0 24 24" width="15" height="15"><path d="M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM16 3v4M8 3v4M4 11h16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';

// The pages of a book follow one another after a rule, and only the first one's title is the book's.
const firstPage = (block: Element): boolean => {
  for (let before = block.previousElementSibling; before; before = before.previousElementSibling)
    if (before.tagName === "HR") return false;
  return true;
};

// The day it speaks of follows the title, and the line that closes the title runs under both, as on screen.
export const datedOn = (page: Document, dateline: Dateline | undefined) => {
  const title = dateline?.said ? page.querySelector<HTMLElement>(TITLED) : null;
  if (!title || !dateline || !firstPage(title)) return;
  const line = page.createElement("p");
  line.className = "dateline";
  line.dataset.day = dateline.day;
  line.innerHTML = CALENDAR;
  const day = page.createElement("span");
  day.textContent = dateline.said;
  line.append(day);
  title.classList.add("title-dated");
  title.after(line);
};

// A page that does not answer by then prints its widgets as their code, as it did before paper drew widgets.
const LAID_WITHIN = 8000;

const NAMED_ROOM = 56;

type OnPaper = {
  readonly figure: Element;
  readonly drawn: Element;
  readonly frame: HTMLIFrameElement;
};

// Paper draws a widget as the screen does, on its light sheet, where it used to print its code.
const widgetsOnPaper = (page: Document): OnPaper[] =>
  Array.from(page.querySelectorAll("figure.code > pre > code.language-widget")).flatMap((code) => {
    const figure = code.closest("figure");
    const source = code.textContent ?? "";
    if (!figure || !source.trim() || notWidget(source)) return [];
    const drawn = page.createElement("figure");
    // Where the screen turns a sheet before it, paper turns one too.
    drawn.className = figure.className.replace(/\bcode\b/, "widget");
    const name = figure.querySelector("figcaption")?.textContent?.trim();
    if (name) {
      const bar = page.createElement("div");
      bar.className = "widget-bar";
      const named = page.createElement("span");
      named.className = "widget-name";
      named.textContent = name;
      bar.append(named);
      drawn.append(bar);
    }
    const frame = page.createElement("iframe");
    frame.className = "lit-widget";
    frame.setAttribute("sandbox", "allow-same-origin");
    frame.setAttribute("referrerpolicy", "no-referrer");
    frame.setAttribute("title", name || t("widgetFrame"));
    frame.setAttribute("style", `height:${SHORTEST}px;color-scheme:light`);
    frame.setAttribute("srcdoc", widgetPage(source, false));
    drawn.append(frame);
    figure.replaceWith(drawn);
    return [{ figure, drawn, frame }];
  });

const PRINTED_FROM_WEB =
  "<style>@media print{figure.plugin-block{overflow:visible!important}figure.plugin-block>img{max-width:100%!important}}</style>";

const FENCES = "figure.code > pre > code[class*='language-']";

// Each block of the book, in order, goes to the plugins its own page is lent to; where they cannot be told apart, only
// to those lent every page.
const lendersOf = ({ drawn, lent, own }: Leaves, blocks: number): LentPages => {
  const each = drawn.flatMap((html, at) => {
    const page = new DOMParser().parseFromString(html, "text/html");
    if (!own) asCode(page);
    const to = lent[at] ?? lentAnywhere();
    return Array.from(page.querySelectorAll(FENCES), () => to);
  });
  return each.length === blocks ? each : Array.from({ length: blocks }, () => lentAnywhere());
};

type Leaves = {
  readonly drawn: readonly string[];
  readonly lent: LentPages;
  /** Whether Tisty draws its diagrams itself. */
  readonly own: boolean;
};

/** Answers how many blocks were left as their code though somebody was to draw them. */
const blocksDrawn = async (
  page: Document,
  book: Leaves,
  across: number,
  highest?: number,
): Promise<number> => {
  const fences = Array.from(page.querySelectorAll(FENCES));
  if (fences.length === 0) return 0;
  const lenders = lendersOf(book, fences.length);
  const blocks = fences
    .map((code) => ({
      figure: code.closest("figure"),
      language: languageOf(code) ?? "",
      source: code.textContent ?? "",
    }))
    .filter(
      ({ language, source }, at) => source.trim() && meantDrawn(language, drawersOf(lenders[at])),
    );
  let left = 0;
  const pictures = await blockPictures(blocks, across, [...new Set(lenders.flat())]);
  for (const { figure, language, source } of blocks) {
    const picture = pictures.get(pictureKey({ language, source }));
    if (!figure || !picture) {
      left += 1;
      continue;
    }
    const drawn = page.createElement("figure");
    drawn.className = figure.className.replace(/\bcode\b/, "plugin-block");
    const image = page.createElement("img");
    image.setAttribute(
      "src",
      `data:image/svg+xml;charset=utf-8,${encodeURIComponent(picture.svg)}`,
    );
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
  }
  if (highest === undefined && page.querySelector("figure.plugin-block"))
    page.head.insertAdjacentHTML("beforeend", PRINTED_FROM_WEB);
  return left;
};

// The page laid out here at the paper's width, so each widget is measured in the very box it prints in.
const laidHere = (html: string, across: number): Promise<HTMLIFrameElement | null> =>
  new Promise((done) => {
    const held = document.createElement("iframe");
    // Laid out to be read, never run: the document's words get no scripts here.
    held.setAttribute("sandbox", "allow-same-origin");
    held.style.cssText = `position:fixed;left:-100000px;top:0;width:${across}px;height:900px;border:0;visibility:hidden`;
    const late = setTimeout(() => {
      held.remove();
      done(null);
    }, LAID_WITHIN);
    held.addEventListener("load", () => {
      clearTimeout(late);
      done(held);
    });
    held.srcdoc = html;
    document.body.append(held);
  });

const heightOf = (frame: HTMLIFrameElement | undefined): number | null => {
  const box = frame?.contentDocument?.querySelector("main.w");
  return box ? tall(Math.max(box.scrollHeight, box.getBoundingClientRect().height)) : null;
};

// A frame never grows on paper and is never split across sheets, so it keeps the height it took here;
// one that will not fit on a sheet, or could not be measured, prints its code, which flows on to the next.
const sizedOnPaper = async (page: Document, drawn: OnPaper[], across: number, highest: number) => {
  if (!drawn.length) return;
  const held = await laidHere(`<!doctype html>${page.documentElement.outerHTML}`, across);
  try {
    const laid = Array.from(
      held?.contentDocument?.querySelectorAll<HTMLIFrameElement>(
        "figure.widget > iframe.lit-widget",
      ) ?? [],
    );
    const whole = laid.length === drawn.length;
    drawn.forEach((one, at) => {
      const high = whole ? heightOf(laid[at]) : null;
      if (high !== null && high <= highest) one.frame.style.height = `${high}px`;
      else one.drawn.replaceWith(one.figure);
    });
  } finally {
    held?.remove();
  }
};

const papered = (page: Document, { leaf, landscape, stamp }: PaperSheet) => {
  page.head.insertAdjacentHTML(
    "beforeend",
    `<style>@page{size:${sizeOf(leaf, landscape)};${PRINTED}}html:not(.tall),html:not(.tall) body{background:#fff;padding:0}html:not(.tall) .page{max-width:none;margin:0;padding:0;border-radius:0;box-shadow:none;background:none}.page>*{content-visibility:visible}.page>hr{break-after:page;height:0;margin:0;background:none}.page>hr::before,.page>hr::after{display:none}.page>:is(h1,h2,h3,h4,h5,h6){break-after:avoid;page-break-after:avoid}.page>:not(hr){break-inside:avoid;page-break-inside:avoid}.page>.turned{break-before:page;page-break-before:always}.page>hr+*,.page>.turned{margin-top:0}</style>`,
  );
  coverOn(page, stamp?.card);
  if (stamp?.credited) creditOn(page);
};

/** A page that travels alone, and how many of its blocks could not be drawn, which the person is told. */
export type Travelling = { readonly html: string; readonly notDrawn: number };

export const webPage = async (
  bodies: string[],
  title: string,
  sheet?: PaperSheet,
  design = sheet?.design ?? laidIn(bodies[0] ?? "").design,
  dateline = sheet?.dateline,
  lent: LentPages = [],
  file?: string,
): Promise<Travelling> => {
  const drawn = await Promise.all(bodies.map(docDrawn));
  if (drawn.length && sheet) drawn[0] = asSeen(drawn[0], sheet);
  const page = new DOMParser().parseFromString(shell(drawn.join("<hr>"), false, task), "text/html");
  const light = lit();
  const tokens = page.head.querySelector("style");
  if (light && tokens) tokens.textContent = `:root{${light}}`;
  // Paper and a page on the web are always light, and the pages of a document wear its design.
  wearDesign(page.documentElement, design, false);
  const font = await fontCarried(design);
  if (font) page.head.insertAdjacentHTML("beforeend", `<style>${font}</style>`);
  page.head.insertAdjacentHTML(
    "afterbegin",
    `<meta name="viewport" content="width=device-width, initial-scale=1"><title>${escaped(title)}</title>`,
  );
  // The widget's name and its margins share the sheet with its frame, and a plugin's drawing has the same room.
  const landscape = sheet?.landscape ?? false;
  const leaf = sheet && sheetFor(sheet.leaf, landscape, "");
  const across = sheet ? writtenAcrossOf(sheet.leaf, landscape) : 0;
  const highest = leaf ? leaf.tall - 2 * leaf.y - NAMED_ROOM : 0;
  const own = tistyDrawsIn(file);
  if (!own) asCode(page);
  const book = { drawn, lent, own };
  const left = PLUGINS
    ? await (sheet ? blocksDrawn(page, book, across, highest) : blocksDrawn(page, book, WEB_ACROSS))
    : 0;
  saidKinds(page, (kind) => t(`said${kind}` as Parameters<typeof t>[0]));
  await iconed(page);
  await coloredAll(page);
  await diagrams(page, false, () => true);
  const unread = page.querySelectorAll("figure.diagram.unreadable").length;
  const widgets = sheet ? widgetsOnPaper(page) : [];
  unlinked(page);
  // Before the cover, which takes the title's place as the page's first block.
  datedOn(page, dateline);
  if (sheet) papered(page, sheet);
  await carried(page);
  if (sheet) await sizedOnPaper(page, widgets, across, highest);
  const html = `<!doctype html>${page.documentElement.outerHTML}`;
  return { html, notDrawn: left + unread };
};
