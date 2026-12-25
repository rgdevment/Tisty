import type { PluginBlock } from "tisty-api";
import { undrawn as asWritten } from "tisty-sheet";
import type { OpenPlugin } from "../api/pluginOpened";
import { fill } from "../locales";
import { placeCopied, placeOf, placeTakenBack } from "../ui/pagePlaces";
import type { Lending } from "../ui/widgeting";
import { argued } from "./argued";
import { addressOf, grounded, wordsIn } from "./blockPicture";
import { type Bridge, BridgeRefusal, type Method } from "./bridge";
import { type Marks, marksOn, type Spot } from "./drawnWords";
import { mountPlugin } from "./frame";
import { handless, handWhile, oneGesture } from "./gesture";
import { ownPlace } from "./homes";
import { blocksOf, grantsOf, MERMAID, openPlugins, type Shown } from "./host";
import { checks, reads } from "./methods";
import { copies, opens } from "./opening";
import { type Live, pictureBlock, type Told } from "./pictureBlock";
import { type Picture, pages, pictured } from "./pictures";
import { namedAfter, saves } from "./saving";

export const BLOCK_GET = "block.get";
export const BLOCK_RESIZE = "block.resize";
export const BLOCK_OPEN = "block.open";
export const BLOCK_SET_DRAWING = "block.setDrawing";
export const BLOCK_CHANGED = "block.changed";
export const BLOCK_DRAWN = "tisty:block-drawn";
export const BLOCK_PRESSED = "tisty:block-pressed";
const BLOCKS = "ui.blocks";
const FENCES = "figure.code > pre > code, figure.diagram > pre > code";
const SHORTEST = 40;
const TALLEST = 12_000;
// Of those that draw in a frame from the start: one with a picture opens its frame only as the person reaches it.
export const MOST_LIVE = 50;
const CLIMBS_AT_MOST = 3;
const CLIMBING_MS = 250;
const CHANGED_WITHIN_MS = 5_000;
const PREFIX = "language-";

export const languageOf = (code: Element): string | undefined => {
  for (const one of code.classList) if (one.startsWith(PREFIX)) return one.slice(PREFIX.length);
  return undefined;
};

const languages = (plugins: readonly OpenPlugin[]) =>
  new Map(blocksOf(plugins).map((one) => [one.item.language, one]));

type Written = { readonly language: string; readonly source: string };

const written = new WeakMap<Element, Written>();

type Lent = {
  readonly by: string;
  readonly framed: boolean;
  readonly open?: () => void;
  readonly changed: (source: string) => void;
  shot: string | null;
  words: readonly string[] | null;
  readonly stopped: () => boolean;
  readonly undrawn: () => void;
  readonly mark: (spots: readonly Spot[]) => void;
  readonly reveal: () => boolean;
};

const lentTo = new WeakMap<Element, Lent>();

// Another plugin, another version of it or another page of its own draws the block otherwise.
const drawerOf = ({ plugin, item }: Shown<PluginBlock>) =>
  JSON.stringify([
    plugin.id,
    plugin.print ?? "",
    item.entry,
    item.window ?? "",
    item.picture ?? "",
    ownPlace(plugin.id),
  ]);

type SpotAt = Omit<Spot, "here">;

const outlined = (drawn: HTMLElement, spots: readonly Spot[]) => {
  if (spots.length === 0) delete drawn.dataset.sought;
  else drawn.dataset.sought = spots.some(({ here }) => here) ? "here" : "found";
};

/** Marks the words found in what a block draws, each where it lies, or the whole block when that cannot be told. */
export const blockMarked = (drawn: HTMLElement, spots: readonly SpotAt[], here?: SpotAt) => {
  const lent = lentTo.get(drawn);
  const all = spots.map((one) => ({ ...one, here: one === here }));
  if (lent) lent.mark(all);
  else outlined(drawn, all);
};

/** Brings into view the word the person is at. */
export const blockRevealed = (drawn: HTMLElement) => {
  if (!lentTo.get(drawn)?.reveal()) drawn.scrollIntoView({ block: "center" });
};

export const blockShot = (drawn: Element): string | null => lentTo.get(drawn)?.shot ?? null;

export const blockWords = (drawn: Element): readonly string[] => {
  const lent = lentTo.get(drawn);
  if (!lent?.shot) return [written.get(drawn)?.source ?? ""];
  lent.words ??= wordsIn(lent.shot);
  return lent.words;
};

export const blockOpens = (drawn: Element): (() => void) | undefined => lentTo.get(drawn)?.open;

export const blockChanged = (drawn: Element, source: string) => lentTo.get(drawn)?.changed(source);

export const blocksAlike = (page: ParentNode, language: string | undefined) =>
  Array.from(page.querySelectorAll<HTMLElement>("figure.plugin-block")).filter(
    (one) => one.dataset.language === language,
  );

export const blockSourceOf = (drawn: Element): Written | undefined => written.get(drawn);

// A block is drawn in its plugin's frame as a whole, so an edit that touches it draws its page again.
export const holdsPluginBlock = (one: Element, plugins = openPlugins()): boolean => {
  if (one.matches("figure.plugin-block") || one.querySelector("figure.plugin-block")) return true;
  const known = languages(plugins);
  if (known.size === 0) return false;
  const codes = one.matches("code") ? [one] : Array.from(one.querySelectorAll("code"));
  return codes.some((code) => known.has(languageOf(code) ?? ""));
};

// A frame says how tall it wants to be; one that keeps climbing stops where it got to.
export const sized = (
  framed: () => HTMLIFrameElement,
  heard?: (height: number) => void,
  shortest = SHORTEST,
  tallest = TALLEST,
) => {
  const climbs: number[] = [];
  return async (args: unknown) => {
    const frame = framed();
    const { height } = argued(args, ["height"]);
    if (typeof height !== "number" || !Number.isFinite(height)) throw new BridgeRefusal("invalid");
    const now = Math.min(tallest, Math.max(shortest, Math.ceil(height)));
    const was = Number.parseFloat(frame.style.height) || shortest;
    heard?.(now);
    if (Math.ceil(was) === now) return null;
    if (now > was) {
      const at = Date.now();
      while (climbs.length && at - climbs[0] > CLIMBING_MS) climbs.shift();
      if (climbs.length >= CLIMBS_AT_MOST) return null;
      climbs.push(at);
    }
    frame.style.height = `${now}px`;
    return null;
  };
};

export type BlockOpener = (
  plugin: string,
  language: string,
  at: number,
  nth: number,
  source: string,
) => void;

export interface BlockReach {
  /** The page is only read, so a block its plugin draws a picture of stays that picture, with no frame to press. */
  readonly still?: boolean;
  readonly open?: BlockOpener;
  readonly title?: () => string;
}

const pressedOn = (drawn: HTMLElement, times: 1 | 2) => {
  const View = drawn.ownerDocument.defaultView;
  if (!View) return;
  const box = drawn.getBoundingClientRect();
  const how = {
    bubbles: true,
    cancelable: true,
    view: View,
    clientX: box.left + box.width / 2,
    clientY: box.top + box.height / 2,
    detail: times,
  };
  drawn.dispatchEvent(new View.MouseEvent("click", how));
  if (times === 2) drawn.dispatchEvent(new View.MouseEvent("dblclick", how));
};

const whereOf = (drawn: HTMLElement, language: string) => {
  const at = placeOf(drawn)?.[0];
  const alike = blocksAlike(drawn.ownerDocument, language);
  return { at: at ?? 0, nth: Math.max(0, alike.indexOf(drawn as HTMLElement)) };
};

// The sheet skips what is far from view, and a plugin that draws there would find that nothing has a size.
const laidOut = (drawn: Element) => {
  const top = drawn.closest<HTMLElement>(".page > *");
  if (top) top.style.contentVisibility = "visible";
};

const sheetOf = (page: Document) =>
  (page.defaultView ?? window)
    .getComputedStyle(page.documentElement)
    .getPropertyValue("--tisty-sheet")
    .trim();

// The fence is drawn by the plugin that declares its language, among those the page is lent to; without it the page
// keeps the code, or the drawing Tisty makes of a diagram.
export function pluginBlocks(
  page: Document,
  plugins: readonly OpenPlugin[],
  reach: BlockReach = {},
): Lending[] {
  for (const one of page.querySelectorAll<HTMLElement>("figure[data-too-many]"))
    delete one.dataset.tooMany;
  const known = languages(plugins);
  if (known.size === 0) return [];
  const drawers = pages(plugins);
  const framed = Array.from(page.querySelectorAll("figure.plugin-block"), (one) => lentTo.get(one));
  let room = MOST_LIVE - framed.filter((one) => one?.framed).length;
  return Array.from(page.querySelectorAll(FENCES)).flatMap((code) => {
    const language = languageOf(code);
    const shown = language === undefined ? undefined : known.get(language);
    const figure = code.closest("figure");
    if (!shown || !figure || language === undefined) return [];
    const { plugin, item } = shown;
    const by = drawers.get(language);
    if (!by) {
      if (room <= 0) {
        figure.dataset.tooMany = fill("pluginBlocksMany", plugin.name, String(MOST_LIVE));
        return [];
      }
      room -= 1;
    }
    const source = code.textContent ?? "";
    const drawn = page.createElement("figure");
    drawn.className = figure.className.replace(/\b(?:code|diagram)\b/, "plugin-block");
    placeCopied(figure, drawn);
    // A comparison marks the block that left and the one that came: the drawing stands for it, mark and all.
    const change = figure.getAttribute("data-change");
    if (change) drawn.dataset.change = change;
    drawn.dataset.language = language;
    written.set(drawn, { language, source });
    figure.replaceWith(drawn);
    let here = true;
    const orderOf = () =>
      Array.from(page.querySelectorAll<HTMLElement>("figure.plugin-block"))
        .filter((one) => known.get(one.dataset.language ?? "")?.plugin.id === plugin.id)
        .indexOf(drawn);
    const { open, title } = reach;
    const opened =
      item.window && open
        ? () => {
            const { at, nth } = whereOf(drawn, language);
            open(plugin.id, language, at, nth, source);
          }
        : undefined;
    const shows = (shot: string | null) => {
      lent.shot = shot && addressOf(shot);
      lent.words = null;
      drawn.classList.add("shows");
      drawn.classList.toggle("drawn", shot !== null);
      drawn.dispatchEvent(new Event(BLOCK_DRAWN, { bubbles: true }));
    };
    const start = (told?: Told, now = source): Live & { readonly bridge: Bridge } => {
      const gesture = oneGesture();
      const hand = handWhile(() => here, gesture);
      let words = now;
      let acts = 0;
      let moved = false;
      const methods: Record<string, Method> = {
        ...reads(plugin.id),
        ...checks(plugin),
        ...opens(plugin.id, () => here, hand),
        ...copies(plugin.id, () => here, hand),
        ...saves(
          plugin.id,
          () => here,
          hand,
          () => namedAfter(title?.() ?? "", orderOf()),
        ),
        [BLOCK_GET]: {
          permission: BLOCKS,
          run: async (args) => {
            argued(args, []);
            return { language, source: words, opens: opened !== undefined };
          },
        },
        [BLOCK_RESIZE]: { permission: BLOCKS, run: sized(() => mounted.frame, told?.resized) },
        [BLOCK_SET_DRAWING]: {
          permission: BLOCKS,
          run: async (args) => {
            const { svg } = argued(args, ["svg"]);
            const shot = svg === null ? null : pictured({ svg });
            shows(shot);
            told?.drawn();
            if (svg !== null && !shot) throw new BridgeRefusal("invalid");
            return null;
          },
        },
        [BLOCK_OPEN]: {
          permission: BLOCKS,
          run: async (args) => {
            const { clicks } = argued(args, ["clicks"]);
            if (clicks !== undefined && clicks !== 1 && clicks !== 2)
              throw new BridgeRefusal("invalid");
            if (!here) throw new BridgeRefusal("stopped");
            if (clicks === undefined && !opened) throw new BridgeRefusal("missing");
            if (!(await hand.claim())?.()) throw handless();
            acts = Math.max(0, acts - 1);
            if (clicks === undefined) opened?.();
            else pressedOn(drawn, clicks);
            return null;
          },
        },
      };
      laidOut(drawn);
      const mounted = mountPlugin(
        drawn,
        { id: plugin.id, page: "block", entry: item.entry },
        {
          methods,
          grants: grantsOf(plugin),
          off: plugin.off,
          acting: () => here && gesture.recent(),
          hand,
          onActed: (walking) => {
            if (walking) told?.walked();
            else acts += 1;
            gesture.made();
            drawn.dispatchEvent(new Event(BLOCK_PRESSED, { bubbles: true }));
          },
          onMoved: () => {
            moved = true;
            told?.moved();
          },
          onStopped: told?.stopped,
        },
        page.documentElement,
      );
      mounted.frame.className = "plugin-block-frame";
      mounted.frame.setAttribute("aria-label", item.title);
      mounted.frame.style.cssText = `display:block;width:100%;border:0;height:${SHORTEST}px`;
      return {
        frame: mounted.frame,
        bridge: mounted.bridge,
        changed: (next) => {
          words = next;
          void mounted.bridge
            .call(BLOCK_CHANGED, { source: next }, CHANGED_WITHIN_MS)
            .catch(() => {});
        },
        used: () => moved || acts > 0,
        stop: mounted.stop,
      };
    };
    const showsPicture = (picture: Picture | null) => {
      const dark = page.documentElement.classList.contains("dark");
      shows(picture && (dark ? grounded(picture.svg, sheetOf(page)) : picture.svg));
    };
    let spots: readonly Spot[] = [];
    let marking: { reveal: boolean } | undefined;
    const lent: Lent = {
      by: drawerOf(shown),
      framed: !by,
      open: opened,
      changed: (now) => (standing ?? live)?.changed(now),
      shot: null,
      words: null,
      stopped: () => standing?.unanswered() ?? live?.bridge.stopped ?? false,
      undrawn: () => {
        drop();
        placeTakenBack(figure, drawn);
        drawn.replaceWith(figure);
      },
      mark: (now) => {
        spots = now;
        const { shot } = lent;
        const mine = { reveal: !!marking?.reveal && now.some((one) => one.here) };
        marking = undefined;
        const lay = (marks: Marks | null) => {
          if (!marks) outlined(drawn, spots);
          standing?.mark(marks);
        };
        if (!standing || !shot || spots.length === 0) return lay(null);
        marking = mine;
        const wanted = () => marking === mine && lent.shot === shot;
        void marksOn(shot, spots, wanted).then((marks) => {
          if (marking !== mine) return;
          marking = undefined;
          lay(lent.shot === shot ? marks : null);
          if (mine.reveal) blockRevealed(drawn);
        });
      },
      reveal: () => {
        if (!marking) return standing?.reveal() ?? false;
        marking.reveal = true;
        return true;
      },
    };
    lentTo.set(drawn, lent);
    const standing =
      by &&
      pictureBlock({
        drawn,
        language,
        source,
        by,
        open: reach.still ? undefined : start,
        shows: showsPicture,
        marked: (are) => outlined(drawn, are ? [] : spots),
      });
    const live = standing ? undefined : start();
    const drop = () => {
      here = false;
      marking = undefined;
      standing?.drop();
      live?.stop();
    };
    return [{ retheme: () => {}, shade: () => {}, drop }];
  });
}

// The plugins a page is lent to changed once it was drawn: a block whose plugin is gone, or is another now, reads as
// before any plugin took it, and one that a plugin draws now is drawn. A block its plugin still draws is left as it stands,
// unless its frame stopped, as when a plugin that failed is put back.
export function pluginBlocksAgain(
  page: Document,
  plugins: readonly OpenPlugin[],
  reach: BlockReach = {},
): Lending[] {
  const known = languages(plugins);
  for (const drawn of page.querySelectorAll("figure.plugin-block")) {
    const lent = lentTo.get(drawn);
    const now = known.get(written.get(drawn)?.language ?? "");
    if (lent && (!now || drawerOf(now) !== lent.by || lent.stopped())) lent.undrawn();
  }
  if (known.has(MERMAID)) for (const one of page.querySelectorAll("figure.diagram")) asWritten(one);
  return pluginBlocks(page, plugins, reach);
}
