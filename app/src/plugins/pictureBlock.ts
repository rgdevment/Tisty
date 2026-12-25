import { zoomOf } from "tisty-editor/read";
import { type Layer, layerOver, shownIn } from "./blockPicture";
import type { Marks } from "./drawnWords";
import { galleryOf } from "./gallery";
import { pointsAt } from "./keyed";
import { givesTheKeys } from "./keysKept";
import type { Picture, Pictured } from "./pictures";

/** The block's own frame, opened inside it. */
export interface Live {
  readonly frame: HTMLIFrameElement;
  changed(source: string): void;
  /** Whether the person did something in it, or scrolled it, that closing it would lose. */
  used(): boolean;
  stop(): void;
}

export interface Told {
  /** It said what it shows, or that it shows its words. */
  drawn(): void;
  resized(height: number): void;
  /** The Tab key walks inside it. */
  walked(): void;
  /** Something in it scrolled, so nothing outside it knows any more where its words lie. */
  moved(): void;
  stopped(): void;
}

interface Needs {
  readonly drawn: HTMLElement;
  readonly language: string;
  readonly source: string;
  readonly by: Pictured;
  /** Opens its frame, over the words the block has now. A page only read has none to open. */
  readonly open?: (told: Told, source: string) => Live;
  /** What stands in the block's place now, or null for its words. */
  readonly shows: (picture: Picture | null) => void;
  /** Whether the words asked to be marked are, each time that changes. */
  readonly marked: (are: boolean) => void;
}

export interface PictureBlock {
  changed(source: string): void;
  /** Nothing answered when its picture was asked for, and no frame of its own is open. */
  unanswered(): boolean;
  /** Marks words of its drawing over whatever stands there, or takes the marks away. */
  mark(marks: Marks | null): void;
  /** Brings the word the person is at into view; false when nothing marks it. */
  reveal(): boolean;
  drop(): void;
}

// The person moves to a block to use it, while a page that scrolls under a still pointer mostly goes on.
// Whatever crosses it in less opens nothing; one that waited for the pointer to stop would show no buttons, as its
// page hears of a pointer only once it moves.
export const DWELLS_MS = 100;
export const STAYS_MS = 250;
export const RESTS_MS = 4_000;
const RESIZED_MS = 250;
const UNTOLD_MS = 1_500;
// A plugin may say what it shows before how tall that is.
const SETTLES_MS = 120;
// A press and its click, or two of them, belong to whichever stood there when they began.
const PRESSED_MS = 500;
const ACROSS = 740;

const FRONT = "display:block;width:100%;border:0;";
const BEHIND = `${FRONT}position:absolute;left:0;top:0;opacity:0;pointer-events:none;`;

type Reached = {
  readonly drawn: HTMLElement;
  readonly wake: () => void;
  /** Closes its frame, unless it holds something of the person's. */
  readonly yields: () => void;
};
const reachable = new WeakMap<Document, Set<Reached>>();

// The next stop of the Tab key is a button inside a block's frame, so the frame is there before the key arrives.
const wakeBeside = (page: Document, from: Element, back: boolean) => {
  const way = back ? Node.DOCUMENT_POSITION_PRECEDING : Node.DOCUMENT_POSITION_FOLLOWING;
  const inOrder = Array.from(page.querySelectorAll<HTMLElement>("figure.plugin-block"));
  const ahead =
    from === page.body
      ? inOrder
      : inOrder.filter((one) => !one.contains(from) && from.compareDocumentPosition(one) & way);
  const next = back ? ahead[ahead.length - 1] : ahead[0];
  for (const one of reachable.get(page) ?? []) if (one.drawn === next) one.wake();
};

const reachedOn = (page: Document): Set<Reached> => {
  const known = reachable.get(page);
  if (known) return known;
  const all = new Set<Reached>();
  reachable.set(page, all);
  page.defaultView?.addEventListener("keydown", (event) => {
    const from = page.activeElement;
    if (event.key === "Tab" && !event.defaultPrevented && from)
      wakeBeside(page, from, event.shiftKey);
  });
  return all;
};

const nearView = (one: HTMLElement) => {
  const high = one.ownerDocument.defaultView?.innerHeight ?? 0;
  const { top, bottom } = one.getBoundingClientRect();
  return bottom > -high && top < 2 * high;
};

/** A block shown as the picture its plugin draws, whose frame opens as the person reaches it and rests after. */
export const pictureBlock = ({
  drawn,
  language,
  source: first,
  by,
  open,
  shows,
  marked,
}: Needs): PictureBlock => {
  const page = drawn.ownerDocument;
  const View = page.defaultView as (Window & typeof globalThis) | null;
  const gallery = galleryOf(page);
  const shown = shownIn(page, by.title, () => {
    if (layer && !forth) layer.across = shown.across;
  });
  let source = first;
  let picture: Picture | null | undefined;
  let fresh = false;
  let width = 0;
  let live: Live | undefined;
  let forth = false;
  let height: number | undefined;
  let told = false;
  let over = false;
  let mouse = false;
  let edited = false;
  let pressed = false;
  let silent = false;
  let inView = !View?.IntersectionObserver;
  let gone = false;
  let marks: Marks | null = null;
  let layer: Layer | undefined;
  let moved = false;
  // The word lies past the edge of a wide drawing, which only the picture can be scrolled to.
  let aside = false;
  let unwanted = () => {};
  let dwelling: ReturnType<typeof setTimeout> | undefined;
  let resting: ReturnType<typeof setTimeout> | undefined;
  let untold: ReturnType<typeof setTimeout> | undefined;
  let settling: ReturnType<typeof setTimeout> | undefined;
  let pressing: ReturnType<typeof setTimeout> | undefined;
  let resizing: ReturnType<typeof setTimeout> | undefined;

  // Boxes come back zoomed with the page's text, while a frame's own lengths do not.
  const boxOf = (one: HTMLElement) => {
    const { width, height } = one.getBoundingClientRect();
    const zoom = zoomOf(page);
    return { width: width / zoom, height: height / zoom };
  };

  const back = () => {
    const spoke = told;
    clearTimeout(resting);
    clearTimeout(untold);
    clearTimeout(settling);
    untold = undefined;
    live = undefined;
    height = undefined;
    told = false;
    if (gone) return;
    if (forth) shown.host.style.display = "block";
    forth = false;
    moved = false;
    mark();
    if (spoke && picture !== undefined) shows(picture);
  };

  const inUse = (one: Live) =>
    (over && !aside) ||
    edited ||
    !fresh ||
    one.used() ||
    page.activeElement === one.frame ||
    page.activeElement === shown.host ||
    (picture === null && inView);

  const yields = () => {
    if (!live || inUse(live)) return;
    live.stop();
    back();
  };

  const laid = (): boolean => {
    aside = false;
    if (!marks || !picture || !fresh || moved) return false;
    layer ??= layerOver(page, drawn);
    if (!drawn.style.position) drawn.style.position = "relative";
    if (!layer.show(marks, picture)) return false;
    aside = !layer.sees();
    layer.across = forth ? 0 : shown.across;
    return true;
  };

  const mark = () => {
    if (!marks && !layer) return;
    const are = laid();
    if (!are) {
      layer?.remove();
      layer = undefined;
    }
    marked(are && !(forth && aside));
  };

  const rest = () => {
    clearTimeout(resting);
    resting = setTimeout(() => {
      yields();
      if (live) rest();
    }, RESTS_MS);
  };

  const front = () => {
    if (!live || forth || pressed || height === undefined || !told) return;
    const { frame } = live;
    const stood = boxOf(shown.host).height;
    const reached = page.hasFocus() && page.activeElement === shown.host;
    forth = true;
    clearTimeout(untold);
    frame.style.cssText = `${FRONT}height:${Math.ceil(stood) === height ? stood : height}px`;
    frame.inert = false;
    shown.host.style.display = "none";
    if (over && mouse) pointsAt(frame, true);
    if (reached) givesTheKeys(frame);
    mark();
  };

  const settled = () => {
    clearTimeout(settling);
    if (Math.ceil(boxOf(shown.host).height) === height) front();
    else settling = setTimeout(front, SETTLES_MS);
  };

  const opened = (): Live | undefined =>
    open?.(
      {
        drawn: () => {
          told = true;
          settled();
        },
        resized: (now) => {
          height = now;
          if (forth) return;
          untold ??= setTimeout(() => {
            told = true;
            front();
          }, UNTOLD_MS);
          settled();
        },
        walked: () => {
          wakeBeside(page, drawn, false);
          wakeBeside(page, drawn, true);
        },
        moved: () => {
          moved = true;
          mark();
        },
        stopped: back,
      },
      source,
    );

  const wake = () => {
    clearTimeout(dwelling);
    if (live || gone) return;
    try {
      live = opened();
    } catch {
      return;
    }
    if (!live) return;
    if (!drawn.style.position) drawn.style.position = "relative";
    live.frame.style.cssText = `${BEHIND}height:${Math.max(40, Math.ceil(boxOf(shown.host).height))}px`;
    live.frame.inert = true;
    rest();
  };

  // A drawing that reaches into the sheet's margin widens its block, not the room it is drawn for.
  const room = () => {
    const own = View?.getComputedStyle(drawn);
    const reach = [own?.marginLeft, own?.marginRight].map((one) =>
      Math.min(0, Number.parseFloat(one ?? "") || 0),
    );
    return Math.round(boxOf(drawn).width + reach[0] + reach[1]);
  };

  const ask = (writing = false) => {
    unwanted();
    const across = room();
    fresh = false;
    if (across <= 0 && View?.ResizeObserver) return;
    width = across || ACROSS;
    unwanted = gallery.ask({
      by,
      block: { language, source },
      width,
      near: () => nearView(drawn),
      done: (one, unanswered = false) => {
        fresh = true;
        silent = unanswered;
        if (writing && !one) return;
        picture = one;
        if (one) void shown.put(one);
        else shown.code(source);
        if (forth) mark();
        else shows(one);
        if (!one && inView) wake();
      },
    });
  };

  const sizes =
    View?.ResizeObserver &&
    new View.ResizeObserver(() => {
      const now = room();
      if (now <= 0 || now === width) return;
      clearTimeout(resizing);
      if (width === 0) ask();
      else resizing = setTimeout(() => ask(), RESIZED_MS);
    });
  const sights =
    View?.IntersectionObserver &&
    new View.IntersectionObserver((all) => {
      inView = all[all.length - 1]?.isIntersecting ?? false;
      if (inView && picture === null) wake();
    });

  const reached: Reached = { drawn, wake, yields };
  const all = reachedOn(page);
  // One frame at a time is lent to the pointer, however many blocks it goes over.
  const reach = () => {
    for (const one of all) if (one !== reached) one.yields();
    wake();
  };
  let moving = false;
  const dwells = (ms: number) => {
    clearTimeout(dwelling);
    dwelling = setTimeout(() => {
      if (!aside) reach();
    }, ms);
  };
  drawn.addEventListener("pointerenter", (event) => {
    over = true;
    mouse = event.pointerType === "mouse";
    moving = false;
    if (mouse) dwells(STAYS_MS);
  });
  drawn.addEventListener("pointermove", (event) => {
    if (moving || event.pointerType !== "mouse") return;
    moving = true;
    dwells(DWELLS_MS);
  });
  const released = () => {
    if (!pressed) return;
    clearTimeout(pressing);
    pressing = setTimeout(() => {
      pressed = false;
      front();
    }, PRESSED_MS);
  };
  drawn.addEventListener("pointerdown", () => {
    clearTimeout(pressing);
    pressed = true;
    reach();
  });
  page.addEventListener("pointerup", released);
  page.addEventListener("pointercancel", released);
  const parted = () => {
    over = false;
    clearTimeout(dwelling);
    if (live && forth && mouse) pointsAt(live.frame, false);
  };
  drawn.addEventListener("pointerleave", parted);
  // A block the page put back as it wrote is told of no leaving: the next move beside it says so.
  const beside = (event: PointerEvent) => {
    if (over && !drawn.contains(event.target as Node | null)) parted();
  };
  page.addEventListener("pointermove", beside, true);
  page.documentElement.addEventListener("pointerleave", parted);
  shown.host.addEventListener("focus", wake);

  all.add(reached);
  const unwatch = gallery.watch(by.plugin, () => ask());
  drawn.append(shown.host);
  sizes?.observe(drawn);
  sights?.observe(drawn);
  ask();

  return {
    changed(now) {
      edited = now !== first;
      source = now;
      live?.changed(now);
      ask(true);
    },
    unanswered: () => silent && !live,
    mark(now) {
      marks = now;
      mark();
      if (aside) yields();
    },
    reveal() {
      if (!layer || (forth && aside)) return false;
      layer.reveal();
      if (!forth) shown.across = layer.across;
      return true;
    },
    drop() {
      gone = true;
      for (const one of [dwelling, resting, untold, settling, pressing, resizing])
        clearTimeout(one);
      page.removeEventListener("pointermove", beside, true);
      page.documentElement.removeEventListener("pointerleave", parted);
      page.removeEventListener("pointerup", released);
      page.removeEventListener("pointercancel", released);
      unwanted();
      unwatch();
      all.delete(reached);
      sizes?.disconnect();
      sights?.disconnect();
      live?.stop();
      layer?.remove();
    },
  };
};
