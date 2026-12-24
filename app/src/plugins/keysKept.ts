import { ON_ITS_WAY_MS } from "./gesture";

const LATELY_MS = 250;
// Chromium was seen to hand over a frame's word before the window knew that the focus had moved.
const KNOWN_WITHIN_MS = 30;
// A frame busy when it was pressed says so late, once the keys went back.
const PRESSED_LATE_MS = 2_000;
// Whoever enters with a screen reader tries again at a person's pace, and a page that takes the keys, at its own.
const HURRIED_MS = 1_000;
const INSISTS_AT = 3;
const HURRYING_MS = 10_000;
const BACKS_AT_MOST = 10;
const A_MINUTE_MS = 60_000;
const WRITTEN_IN = "input, textarea, [contenteditable]:not([contenteditable='false'])";

const NEVER = Number.NEGATIVE_INFINITY;
const lately = (at: number, ms = LATELY_MS) => performance.now() - at < ms;

interface Back {
  readonly at: number;
  readonly hurried: boolean;
}

interface Guard {
  readonly trusted: boolean;
  readonly onInsisted: () => void;
  readonly backs: Back[];
  pressedAt: number;
}

const guards = new Map<Element, Guard>();
const watched = new WeakSet<Document>();
// Where the person took the keys themselves, or Tisty for them; a frame that took them stays out of it until judged.
let place: Element | null = null;
let placedAt = NEVER;
let walkedAt = NEVER;
let leaving: ReturnType<typeof setTimeout> | undefined;
let judging: { readonly frame: Element; readonly timer: ReturnType<typeof setTimeout> } | undefined;

// Into the pages of Tisty's own; a plugin's frame is sealed, and is as far as this sees.
const innermost = (page: Document): Element | null => {
  watches(page);
  const at = page.activeElement;
  const inside = at?.localName === "iframe" ? (at as HTMLIFrameElement).contentDocument : null;
  return inside ? innermost(inside) : at;
};

const outermost = (page: Document): Document => {
  const around = page.defaultView?.frameElement?.ownerDocument;
  return around ? outermost(around) : page;
};

const written = (at: Element | null): at is HTMLElement =>
  at?.isConnected === true && (at.localName === "iframe" || at.matches(WRITTEN_IN));

const nowhere = (at: Element | null) => at === null || (at.localName === "body" && !written(at));

const settles = (at: Element | null) => {
  clearTimeout(leaving);
  clearTimeout(judging?.timer);
  judging = undefined;
  if (place === at) return;
  place = at;
  placedAt = performance.now();
};

const meant = ({ trusted, pressedAt }: Guard) =>
  trusted || (pressedAt > placedAt && lately(pressedAt)) || lately(walkedAt) || !written(place);

/** Gives the keys to something because Tisty means to. */
export const givesTheKeys = (to: HTMLElement) => {
  to.focus({ preventScroll: true });
  settles(to);
};

const insists = (backs: readonly Back[]) =>
  backs.length > BACKS_AT_MOST ||
  backs.filter(({ at, hurried }) => hurried && lately(at, HURRYING_MS)).length >= INSISTS_AT;

const judged = (page: Document, frame: Element, guard: Guard, came: number) => {
  judging = undefined;
  if (innermost(page) !== frame) return looks(page);
  if (meant(guard) || !written(place)) return settles(frame);
  const { backs } = guard;
  while (backs.length && !lately(backs[0].at, A_MINUTE_MS)) backs.shift();
  const last = backs[backs.length - 1];
  backs.push({
    at: performance.now(),
    hurried: last !== undefined && came - last.at < HURRIED_MS,
  });
  givesTheKeys(place);
  if (insists(backs)) guard.onInsisted();
};

const looks = (page: Document) => {
  if (guards.size === 0) return;
  // While another program is in front the engines forget where the keys were, and the person did not.
  if (!page.hasFocus()) return;
  const now = innermost(page);
  clearTimeout(leaving);
  // On its way from one place to another the focus is nowhere for a moment, which is not where the person went.
  if (nowhere(now)) {
    leaving = setTimeout(() => nowhere(innermost(page)) && settles(now), ON_ITS_WAY_MS);
    return;
  }
  const guard = now && guards.get(now);
  if (!guard || now === place || meant(guard)) return settles(now);
  if (judging?.frame === now) return;
  clearTimeout(judging?.timer);
  judging = {
    frame: now,
    timer: setTimeout(judged, ON_ITS_WAY_MS, page, now, guard, performance.now()),
  };
};

/** The person went on to the next stop with the Tab key, in a frame that hears its own keys. */
export const walks = () => {
  walkedAt = performance.now();
};

const pressedOn = (frame: Element, guard: Guard) => {
  guard.pressedAt = performance.now();
  const last = guard.backs[guard.backs.length - 1];
  if (!last || !lately(last.at, PRESSED_LATE_MS)) return;
  guard.backs.pop();
  givesTheKeys(frame as HTMLElement);
};

// The first press on a block shown as a picture lands on what stands around its frame.
const pressedAround = ({ target }: Event) => {
  for (const [frame, guard] of guards)
    if (frame.parentElement?.contains(target as Node)) pressedOn(frame, guard);
};

function watches(page: Document) {
  const view = page.defaultView;
  if (!view || watched.has(page)) return;
  watched.add(page);
  const looksAgain = () => looks(outermost(page));
  view.addEventListener("focusin", looksAgain, true);
  view.addEventListener("focus", looksAgain);
  view.addEventListener("blur", looksAgain);
  view.addEventListener("pointerdown", pressedAround, true);
  view.addEventListener("keydown", ({ key }) => key === "Tab" && walks(), true);
}

export interface KeysKept {
  /** The person pressed inside the frame. */
  pressed(): void;
  /** The frame says that the keys came to it, or left it: from one frame to another the window hears nothing. */
  turned(): void;
  stop(): void;
}

// WebKit lets any frame take the focus, and Chromium one that was just pressed: a page that did so by itself would read
// what the person goes on writing elsewhere. So it goes back, unless they pressed, walked there or Tisty gave it. One of
// Tisty's own is trusted with it: a screen reader takes the focus into a frame just as such a page does.
export function keysKept(
  frame: HTMLIFrameElement,
  trusted: boolean,
  onInsisted: () => void,
): KeysKept {
  const guard: Guard = { trusted, onInsisted, backs: [], pressedAt: NEVER };
  guards.set(frame, guard);
  watches(frame.ownerDocument);
  looks(outermost(frame.ownerDocument));
  return {
    pressed: () => pressedOn(frame, guard),
    turned() {
      const page = outermost(frame.ownerDocument);
      looks(page);
      setTimeout(looks, KNOWN_WITHIN_MS, page);
    },
    stop() {
      guards.delete(frame);
      if (guards.size === 0) return settles(null);
      if (judging?.frame !== frame) return;
      clearTimeout(judging.timer);
      judging = undefined;
    },
  };
}
