import { zoomOf } from "tisty-editor/read";
import type { OpenPlugin } from "../api/pluginOpened";
import { inert } from "./inert";
import { onChange } from "./lacking";
import { lookNow, onLook } from "./look";
import {
  type BlockSource,
  type Drawer,
  drawer,
  PICTURE_WITHIN_MS,
  type Picture,
  type Pictured,
} from "./pictures";
import { onSettings } from "./settingsTold";

// The next words of a block being written come soon after, and starting the page again costs more than waiting.
export const LINGERS_MS = 3_000;
const SILENT_AT_MOST = 2;
const KEPT_AT_MOST = 6_000_000;
// What cleaning a drawing takes away, so one that needs it is shown by its own page.
const FOREIGN = /<(?:[\w-]+:)?foreignObject[\s/>]/i;

type Kept = { readonly plugin: string; readonly picture: Picture };

const kept = new Map<string, Kept>();
let keptSize = 0;

const forget = (key: string) => {
  keptSize -= kept.get(key)?.picture.svg.length ?? 0;
  kept.delete(key);
};

const keep = (key: string, one: Kept) => {
  forget(key);
  kept.set(key, one);
  keptSize += one.picture.svg.length;
  for (const oldest of kept.keys()) {
    if (keptSize <= KEPT_AT_MOST) return;
    forget(oldest);
  }
};

// What a plugin drew before its data changed is not kept, even when it arrives after.
const renewals = new Map<string, number>();

export const forgetPictures = (plugin: string) => {
  renewals.set(plugin, (renewals.get(plugin) ?? 0) + 1);
  for (const [key, one] of [...kept]) if (one.plugin === plugin) forget(key);
};

export interface Wanted {
  readonly by: Pictured;
  readonly block: BlockSource;
  readonly width: number;
  /** Whether it is worth drawing before the others. */
  readonly near: () => boolean;
  /** Null for one its page cannot draw, or was silent or stopped when asked. */
  readonly done: (picture: Picture | null, unanswered?: boolean) => void;
}

type Line = {
  readonly queue: { readonly key: string; readonly one: Wanted; gone: boolean }[];
  open?: Drawer;
  zoom?: number;
  running: boolean;
  closing?: ReturnType<typeof setTimeout>;
  silent: number;
};

type Watched = { readonly heard: Set<() => void>; readonly off: () => void };

export interface Gallery {
  /** Asks for one picture, and gives how to stop wanting it. */
  ask(one: Wanted): () => void;
  /** Heard when what the page shows may be old: its look changed, or what the plugin reads. */
  watch(plugin: OpenPlugin, again: () => void): () => void;
}

const lineOf = ({ plugin, page }: Pictured) =>
  JSON.stringify([plugin.id, plugin.print ?? "", plugin.granted, page]);

const inSight = (page: Document) =>
  page.hidden
    ? new Promise<void>((done) =>
        page.addEventListener("visibilitychange", () => done(), { once: true }),
      )
    : Promise.resolve();

const onZoom = (page: Document, hear: () => void): (() => void) => {
  let last = zoomOf(page);
  const Watching = page.defaultView?.MutationObserver ?? MutationObserver;
  const watching = new Watching(() => {
    const now = zoomOf(page);
    if (now === last) return;
    last = now;
    hear();
  });
  watching.observe(page.documentElement, { attributes: true, attributeFilter: ["style"] });
  return () => watching.disconnect();
};

/** One unseen frame of each plugin draws, in turn, what a page shows as pictures, and goes once nothing waits. */
const made = (page: Document): Gallery => {
  const root = page.documentElement;
  const lines = new Map<string, Line>();
  // Letters measure otherwise under another text size, so a drawing is of the size it was made under.
  const lookKey = () => JSON.stringify([lookNow(root), zoomOf(page)]);
  const darkNow = () => root.dataset.theme === "dark" || root.classList.contains("dark");

  const watching = new Map<string, Watched>();
  const watched = (plugin: string): Watched => {
    const heard = new Set<() => void>();
    const again = () => {
      for (const one of [...heard]) one();
    };
    const renewed = () => {
      forgetPictures(plugin);
      again();
    };
    const all = [
      onLook(again, root),
      onZoom(page, again),
      onChange(plugin, renewed),
      onSettings(plugin, renewed),
    ];
    return {
      heard,
      off: () => {
        for (const off of all) off();
      },
    };
  };

  const shut = (line: Line) => {
    clearTimeout(line.closing);
    line.open?.stop();
    line.open = undefined;
  };

  // A block that fails to take its picture leaves the others theirs.
  const told = (
    { gone, one }: Line["queue"][number],
    picture: Picture | null,
    unanswered = false,
  ) => {
    if (gone) return;
    try {
      one.done(picture, unanswered);
    } catch (error) {
      console.error(error);
    }
  };

  const drawnBy = async (line: Line, { key, one }: Line["queue"][number]) => {
    const { by, block, width } = one;
    const since = () => `${renewals.get(by.plugin.id) ?? 0} ${lookKey()}`;
    const began = since();
    const dark = darkNow();
    const zoom = zoomOf(page);
    // A page may keep what its letters measured, so one opened under another text size is not asked again.
    if (line.open?.stopped || line.zoom !== zoom) shut(line);
    line.zoom = zoom;
    line.open ??= drawer(by, width, dark, root, zoom);
    const drawn = await line.open.draw({ ...block, width, dark }, PICTURE_WITHIN_MS);
    if (!drawn || FOREIGN.test(drawn.svg)) return null;
    const picture = { ...drawn, svg: inert(drawn.svg) };
    if (began === since()) keep(key, { plugin: by.plugin.id, picture });
    return picture;
  };

  const run = async (line: Line) => {
    if (line.running) return;
    line.running = true;
    clearTimeout(line.closing);
    while (line.queue.length > 0) {
      await inSight(document);
      const near = line.queue.findIndex(({ gone, one }) => !gone && one.near());
      const [next] = line.queue.splice(Math.max(0, near), 1);
      if (next.gone) continue;
      const held = kept.get(next.key)?.picture;
      try {
        const picture = held ?? (await drawnBy(line, next));
        line.silent = 0;
        told(next, picture);
      } catch {
        shut(line);
        line.silent += 1;
        told(next, null, true);
        if (line.silent < SILENT_AT_MOST) continue;
        for (const left of line.queue.splice(0)) told(left, null, true);
        line.silent = 0;
      }
    }
    line.running = false;
    line.closing = setTimeout(() => shut(line), LINGERS_MS);
  };

  return {
    ask(one) {
      const id = lineOf(one.by);
      const key = JSON.stringify([id, one.block.language, one.block.source, one.width, lookKey()]);
      const line = lines.get(id) ?? { queue: [], running: false, silent: 0 };
      lines.set(id, line);
      const next = { key, one, gone: false };
      const held = kept.get(key)?.picture;
      if (held) one.done(held);
      else {
        line.queue.push(next);
        void Promise.resolve().then(() => run(line));
      }
      return () => {
        next.gone = true;
      };
    },
    watch({ id }, again) {
      const one = watching.get(id) ?? watched(id);
      watching.set(id, one);
      one.heard.add(again);
      return () => {
        one.heard.delete(again);
        if (one.heard.size > 0 || watching.get(id) !== one) return;
        watching.delete(id);
        one.off();
      };
    },
  };
};

const galleries = new WeakMap<Document, Gallery>();

export const galleryOf = (page: Document): Gallery => {
  const one = galleries.get(page) ?? made(page);
  galleries.set(page, one);
  return one;
};
