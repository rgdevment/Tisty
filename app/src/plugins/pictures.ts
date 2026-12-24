import type { BlockDrawArgs } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { lit } from "../ui/lit";
import { mountPlugin } from "./frame";
import { blocksOf, grantsOf } from "./host";
import { checks, reads } from "./methods";

export type BlockSource = Pick<BlockDrawArgs, "language" | "source">;

export const BLOCK_DRAW = "block.draw";
export const PICTURE_WITHIN_MS = 8_000;
// A document of many blocks takes longer, but a plugin never keeps the person waiting past its share for each.
export const PICTURES_WITHIN_MS = 20_000;
export const EACH_PICTURE_MS = 1_000;
export const WEB_ACROSS = 740;
const LONGEST = 900_000;
// On its longest side: past what a sheet or a Word page shows, and what a canvas draws at twice its size.
const LARGEST = 2_000;
const HIGH = 900;
const MOST_LETTERS = 2_000;
const MOST_TIMES_TALLER = 100;
const MOST_ABOVE = 200;

const COSTLIEST = 200_000;

const SVG = "http://www.w3.org/2000/svg";
const XLINK = "http://www.w3.org/1999/xlink";
const DECLARES = /<!(?:doctype|entity)/i;
// Half of a pair no address can carry, so an image made of it would stop the whole document from leaving.
const HALVED = /\p{Surrogate}/u;
const PIXELS = /^\s*(\d+(?:\.\d+)?)(?:px)?\s*$/;

export interface Picture {
  readonly svg: string;
  readonly title: string;
  readonly letters?: number;
  readonly whole?: boolean;
  readonly above?: number;
}

export type Pictured = {
  readonly plugin: OpenPlugin;
  readonly page: string;
  readonly title: string;
};

export const pictureKey = ({ language, source }: BlockSource): string => `${language}\n${source}`;

const pixels = (said: string | null): number => Number(PIXELS.exec(said ?? "")?.[1] ?? 0);

// The id a `use` names, as the engine reads it: trimmed and decoded.
const namedBy = (use: Element): string => {
  const said = (use.getAttribute("href") ?? use.getAttributeNS(XLINK, "href") ?? "").trim();
  try {
    return decodeURIComponent(said.slice(1));
  } catch {
    return said.slice(1);
  }
};

// What drawing it costs once each `use` stands for what it copies: copies of copies grow by powers, so a few
// lines would hang the window that draws them.
const costOf = (root: Element): number => {
  const known = new Map<string, number>();
  // Met again while it is being measured, it copies itself: it never ends.
  const measuring = new Set<string>();
  const worth = (to: string): number => {
    const held = known.get(to);
    if (held !== undefined) return held;
    if (measuring.has(to)) return Number.POSITIVE_INFINITY;
    const target = named.get(to);
    if (!target) return 0;
    measuring.add(to);
    const cost = of(target);
    measuring.delete(to);
    known.set(to, cost);
    return cost;
  };
  const of = (one: Element): number => {
    let cost = 1 + one.getElementsByTagName("*").length;
    const inside: Element[] = Array.from(one.getElementsByTagNameNS(SVG, "use"));
    if (one.localName === "use") inside.push(one);
    for (const use of inside) {
      cost += worth(namedBy(use));
      if (cost > COSTLIEST) return cost;
    }
    return cost;
  };
  // An id said twice is the first one's.
  const named = new Map<string, Element>();
  for (const one of [root, ...root.querySelectorAll("[id]")])
    if (one.id && !named.has(one.id)) named.set(one.id, one);
  return of(root);
};

// What the plugin answered, only as an image of a known size: its markup never enters a page of Tisty's.
export const pictured = (said: unknown, largest = LARGEST): string | null => {
  const svg = (said as { svg?: unknown } | null)?.svg;
  if (typeof svg !== "string" || svg.length > LONGEST) return null;
  if (DECLARES.test(svg) || HALVED.test(svg)) return null;
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  const root = read.documentElement;
  if (root.localName !== "svg" || root.namespaceURI !== SVG) return null;
  if (read.getElementsByTagName("parsererror").length || costOf(root) > COSTLIEST) return null;
  const box = (root.getAttribute("viewBox") ?? "")
    .trim()
    .split(/[\s,]+/)
    .map(Number);
  const boxed = box.length === 4 && box.every(Number.isFinite) && box[2] > 0 && box[3] > 0;
  const wide = pixels(root.getAttribute("width")) || (boxed ? box[2] : 0);
  const high = pixels(root.getAttribute("height")) || (boxed ? box[3] : 0);
  if (!(wide > 0 && high > 0)) return null;
  if (!boxed) root.setAttribute("viewBox", `0 0 ${wide} ${high}`);
  const scale = Math.min(1, largest / Math.max(wide, high));
  root.setAttribute("width", String(wide * scale));
  root.setAttribute("height", String(high * scale));
  root.removeAttribute("style");
  return new XMLSerializer().serializeToString(root);
};

const timesTaller = (svg: string): number => {
  const root = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
  return Number(root.getAttribute("height")) / Number(root.getAttribute("width"));
};

const measuredIn = (said: unknown, svg: string): Omit<Picture, "svg" | "title"> => {
  const { letters, whole, above } = said as Record<"letters" | "whole" | "above", unknown>;
  const room = typeof above === "number" && above > 0 && above <= MOST_ABOVE ? { above } : {};
  if (typeof letters !== "number" || !(letters > 0 && letters <= MOST_LETTERS)) return room;
  return timesTaller(svg) <= MOST_TIMES_TALLER ? { letters, whole: whole === true, ...room } : room;
};

export const pages = (plugins: readonly OpenPlugin[]): Map<string, Pictured> =>
  new Map(
    blocksOf(plugins).flatMap(({ plugin, item }) =>
      item.picture
        ? [[item.language, { plugin, page: item.picture, title: item.title }] as const]
        : [],
    ),
  );

// The size of the words on paper and on the web, which a page not drawn on the screen has no other way to know.
const WORDS = 15;

// In the window but unseen: a frame outside it, or one not displayed, is never told to draw.
const roomFor = (width: number, dark: boolean): HTMLElement => {
  const room = document.createElement("div");
  room.inert = true;
  room.setAttribute("aria-hidden", "true");
  if (dark) room.dataset.theme = "dark";
  room.style.cssText = `${dark ? "" : lit()};position:fixed;left:0;top:0;width:${width}px;height:${HIGH}px;font-size:${WORDS}px;opacity:0;pointer-events:none;z-index:-1`;
  document.body.append(room);
  return room;
};

export interface Drawer {
  // Null for a block its page cannot draw; a page that is silent or stopped throws.
  draw(about: BlockDrawArgs, withinMs: number): Promise<Picture | null>;
  stop(): void;
  readonly stopped: boolean;
}

export const drawer = (
  { plugin, page, title }: Pictured,
  width: number,
  dark: boolean,
  look?: HTMLElement,
  zoom = 1,
): Drawer => {
  const room = roomFor(width, dark);
  room.style.zoom = String(zoom);
  try {
    const { frame, bridge } = mountPlugin(
      room,
      { id: plugin.id, page: "block-picture", entry: page },
      {
        methods: { ...reads(plugin.id), ...checks(plugin) },
        grants: grantsOf(plugin),
        off: plugin.off,
      },
      look ?? room,
    );
    frame.style.cssText = "display:block;width:100%;height:100%;border:0";
    return {
      async draw(about, withinMs) {
        room.style.width = `${about.width}px`;
        try {
          const said = await bridge.call(BLOCK_DRAW, about, withinMs);
          const svg = pictured(said);
          return svg ? { svg, title, ...measuredIn(said, svg) } : null;
        } catch (error) {
          if ((error as { code?: unknown } | null)?.code === "failed") return null;
          throw error;
        }
      },
      stop() {
        bridge.stop();
        room.remove();
      },
      get stopped() {
        return bridge.stopped;
      },
    };
  } catch (error) {
    room.remove();
    throw error;
  }
};

// A plugin that does not answer in time, or stops, leaves the rest of its blocks as their code.
const drawnBy = async (
  by: Pictured,
  asked: readonly BlockSource[],
  width: number,
  dark: boolean,
  found: Map<string, Picture>,
) => {
  const until = Date.now() + PICTURES_WITHIN_MS + asked.length * EACH_PICTURE_MS;
  let one: Drawer | undefined;
  try {
    one = drawer(by, width, dark);
    for (const { language, source } of asked) {
      const left = Math.min(PICTURE_WITHIN_MS, until - Date.now());
      if (left <= 0) return;
      const picture = await one.draw({ language, source, width, dark }, left);
      if (picture) found.set(pictureKey({ language, source }), picture);
    }
  } catch {
    return;
  } finally {
    one?.stop();
  }
};

/** The blocks their plugins drew for where no page runs, by `pictureKey`; any other stays as its code. */
export const blockPictures = async (
  asked: readonly BlockSource[],
  width: number,
  plugins: readonly OpenPlugin[],
  dark = false,
): Promise<ReadonlyMap<string, Picture>> => {
  const known = pages(plugins);
  const work = new Map<string, { by: Pictured; blocks: Map<string, BlockSource> }>();
  for (const one of asked) {
    const by = known.get(one.language);
    if (!by || !one.source.trim()) continue;
    const at = `${by.plugin.id}/${by.page}`;
    const held = work.get(at) ?? { by, blocks: new Map() };
    held.blocks.set(pictureKey(one), one);
    work.set(at, held);
  }
  const found = new Map<string, Picture>();
  await Promise.all(
    Array.from(work.values(), ({ by, blocks }) =>
      drawnBy(by, Array.from(blocks.values()), Math.round(width), dark, found),
    ),
  );
  return found;
};

export type Looks = { readonly light: string; readonly dark: string } | null;

export const blockLooks = async (
  asked: readonly BlockSource[],
  width: number,
  plugins: readonly OpenPlugin[],
): Promise<(block: BlockSource) => Looks | undefined> => {
  const known = pages(plugins);
  const [light, dark] = await Promise.all([
    blockPictures(asked, width, plugins, false),
    blockPictures(asked, width, plugins, true),
  ]);
  return (block) => {
    if (!known.has(block.language) || !block.source.trim()) return undefined;
    const [day, night] = [light, dark].map((one) => one.get(pictureKey(block))?.svg);
    return day && night ? { light: day, dark: night } : null;
  };
};
