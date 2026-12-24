import { ON_ITS_WAY_MS } from "./gesture";

const LATELY_MS = 250;
// Chromium was seen to hand over a frame's word before the window knew that the focus had moved.
const KNOWN_WITHIN_MS = 30;
// A frame busy when it was pressed says so late, once the keys went back.
const PRESSED_LATE_MS = 2_000;
const INSISTS_AT = 3;
const INSISTING_MS = 10_000;
const WRITTEN_IN = "input, textarea, [contenteditable]:not([contenteditable='false'])";

const NEVER = Number.NEGATIVE_INFINITY;
const lately = (at: number, ms = LATELY_MS) => performance.now() - at < ms;

interface Guard {
  readonly onInsisted: () => void;
  readonly backs: number[];
  pressedAt: number;
  backAt: number;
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

const meant = ({ pressedAt }: Guard) =>
  (pressedAt > placedAt && lately(pressedAt)) || lately(walkedAt) || !written(place);

/** Gives the keys to something because Tisty means to. */
export const givesTheKeys = (to: HTMLElement) => {
  to.focus({ preventScroll: true });
  settles(to);
};

const judged = (frame: Element, guard: Guard) => {
  judging = undefined;
  if (innermost(document) !== frame) return looks();
  if (meant(guard) || !written(place)) return settles(frame);
  const now = performance.now();
  const { backs } = guard;
  while (backs.length && now - backs[0] > INSISTING_MS) backs.shift();
  backs.push(now);
  guard.backAt = now;
  givesTheKeys(place);
  if (backs.length >= INSISTS_AT) guard.onInsisted();
};

const looks = () => {
  // While another program is in front the engines forget where the keys were, and the person did not.
  if (!document.hasFocus()) return;
  const now = innermost(document);
  clearTimeout(leaving);
  // On its way from one place to another the focus is nowhere for a moment, which is not where the person went.
  if (nowhere(now)) {
    leaving = setTimeout(() => nowhere(innermost(document)) && settles(now), ON_ITS_WAY_MS);
    return;
  }
  const guard = now && guards.get(now);
  if (!guard || now === place || meant(guard)) return settles(now);
  if (judging?.frame === now) return;
  clearTimeout(judging?.timer);
  judging = { frame: now, timer: setTimeout(judged, ON_ITS_WAY_MS, now, guard) };
};

/** The person went on to the next stop with the Tab key, in a frame that hears its own keys. */
export const walks = () => {
  walkedAt = performance.now();
};

const pressedOn = (frame: Element, guard: Guard) => {
  guard.pressedAt = performance.now();
  if (!lately(guard.backAt, PRESSED_LATE_MS)) return;
  guard.backAt = NEVER;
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
  view.addEventListener("focusin", looks, true);
  view.addEventListener("focus", looks);
  view.addEventListener("blur", looks);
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
// what the person goes on writing elsewhere. So it goes back, unless they pressed, walked there or Tisty gave it.
export function keysKept(frame: HTMLIFrameElement, onInsisted: () => void): KeysKept {
  const guard: Guard = { onInsisted, backs: [], pressedAt: NEVER, backAt: NEVER };
  guards.set(frame, guard);
  watches(frame.ownerDocument);
  looks();
  return {
    pressed: () => pressedOn(frame, guard),
    turned() {
      looks();
      setTimeout(looks, KNOWN_WITHIN_MS);
    },
    stop() {
      guards.delete(frame);
      if (judging?.frame !== frame) return;
      clearTimeout(judging.timer);
      judging = undefined;
    },
  };
}
