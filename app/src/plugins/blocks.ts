import type { OpenPlugin, PluginBlock } from "tisty-api";
import { placeCopied, placeOf, placeTakenBack } from "../ui/pagePlaces";
import type { Lending } from "../ui/widgeting";
import { BridgeRefusal, type Method } from "./bridge";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { blocksOf, grantsOf, openPlugins, type Shown } from "./host";
import { checks, reads } from "./methods";
import { opens } from "./opening";

export const BLOCK_READ = "block.read";
export const BLOCK_SIZE = "block.size";
export const BLOCK_OPEN = "block.open";
const BLOCKS = "ui.blocks";
const SHORTEST = 40;
const TALLEST = 2400;
const CLIMBS_AT_MOST = 3;
const CLIMBING_MS = 250;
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
  readonly stopped: () => boolean;
  readonly undrawn: () => void;
};

const lentTo = new WeakMap<Element, Lent>();

// Another plugin, another version of it or another page of its own draws the block otherwise.
const drawerOf = ({ plugin, item }: Shown<PluginBlock>) =>
  JSON.stringify([plugin.id, plugin.print ?? "", item.entry, item.window ?? ""]);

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
export const sized = (frameOf: () => HTMLIFrameElement, shortest = SHORTEST) => {
  const climbs: number[] = [];
  return async (args: unknown) => {
    const height = (args as { height?: unknown } | null)?.height;
    if (typeof height !== "number" || !Number.isFinite(height)) throw new BridgeRefusal("invalid");
    const now = Math.min(TALLEST, Math.max(shortest, Math.ceil(height)));
    const frame = frameOf();
    const was = Number.parseFloat(frame.style.height) || shortest;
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

const whereOf = (drawn: HTMLElement, language: string) => {
  const at = placeOf(drawn)?.[0];
  const alike = Array.from(drawn.ownerDocument.querySelectorAll("figure.plugin-block")).filter(
    (one) => (one as HTMLElement).dataset.language === language,
  );
  return { at: at ?? 0, nth: Math.max(0, alike.indexOf(drawn)) };
};

// The fence is drawn by the plugin that declares its language; without it the page keeps the code.
export function pluginBlocks(
  page: Document,
  plugins = openPlugins(),
  onOpen?: BlockOpener,
): Lending[] {
  const known = languages(plugins);
  if (known.size === 0) return [];
  return Array.from(page.querySelectorAll("figure.code > pre > code")).flatMap((code) => {
    const language = languageOf(code);
    const shown = language === undefined ? undefined : known.get(language);
    const figure = code.closest("figure");
    if (!shown || !figure || language === undefined) return [];
    const { plugin, item } = shown;
    const source = code.textContent ?? "";
    const drawn = page.createElement("figure");
    drawn.className = figure.className.replace(/\bcode\b/, "plugin-block");
    placeCopied(figure, drawn);
    drawn.dataset.language = language;
    written.set(drawn, { language, source });
    figure.replaceWith(drawn);
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const methods: Record<string, Method> = {
      ...reads(plugin.id),
      ...checks(plugin),
      ...opens(plugin.id, () => here, hand),
      [BLOCK_READ]: { permission: BLOCKS, run: async () => ({ language, source }) },
      [BLOCK_SIZE]: { permission: BLOCKS, run: sized(() => mounted.frame) },
    };
    if (item.window && onOpen)
      methods[BLOCK_OPEN] = {
        permission: BLOCKS,
        run: async () => {
          if (!here) throw new BridgeRefusal("stopped");
          // A window comes to the front, so only a click or a key opens it, never the page on its own.
          if (!(await hand.claim())?.()) throw new BridgeRefusal("denied");
          const { at, nth } = whereOf(drawn, language);
          onOpen(plugin.id, language, at, nth, source);
          return null;
        },
      };
    const mounted = mountPlugin(
      drawn,
      { id: plugin.id, page: "block", entry: item.entry },
      { methods, grants: grantsOf(plugin), off: plugin.off, onActed: gesture.made },
      page.documentElement,
    );
    mounted.frame.className = "plugin-block-frame";
    mounted.frame.title = item.title;
    mounted.frame.style.cssText = `display:block;width:100%;border:0;height:${SHORTEST}px`;
    const drop = () => {
      here = false;
      mounted.stop();
    };
    lentTo.set(drawn, {
      by: drawerOf(shown),
      stopped: () => mounted.bridge.stopped,
      undrawn: () => {
        drop();
        placeTakenBack(figure, drawn);
        drawn.replaceWith(figure);
      },
    });
    return [{ retheme: () => {}, shade: () => {}, drop }];
  });
}

// The plugins open changed under a page already drawn: a block whose plugin is gone, or is another now, reads as
// its code again, and one that a plugin draws now is drawn. A block its plugin still draws is left as it stands,
// unless its frame stopped, as when a plugin that failed is put back.
export function pluginBlocksAgain(
  page: Document,
  plugins = openPlugins(),
  onOpen?: BlockOpener,
): Lending[] {
  const known = languages(plugins);
  for (const drawn of page.querySelectorAll("figure.plugin-block")) {
    const lent = lentTo.get(drawn);
    const now = known.get(written.get(drawn)?.language ?? "");
    if (lent && (!now || drawerOf(now) !== lent.by || lent.stopped())) lent.undrawn();
  }
  return pluginBlocks(page, plugins, onOpen);
}
