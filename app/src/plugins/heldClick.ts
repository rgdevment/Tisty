import type { Abilities } from "tisty-platform";
import type { Bridge } from "./bridge";
import { PING_METHOD } from "./health";

const PRESSED =
  "button, a[href], summary, [role='button'], [role='link'], [role='tab'], [role='option'], [role='menuitem'], [role='treeitem'], [role='row']";
export const HELD_AT_MOST_MS = 2_000;
// A frame slower than this was held up, and may answer before it gets to its keys.
const PROMPT_MS = 30;
const AGAIN_MS = 80;

// A press there places the caret, opens a list or starts a drag, and none of them can be made again later.
const LEFT_ALONE = "input, textarea, select, [contenteditable], [draggable='true']";

const QUIETLY = { preventScroll: true, focusVisible: false } as FocusOptions;

// As a click does where it focuses no button by itself: the nearest one meant to take the focus does, or nothing.
const focusesNearest = (control: HTMLElement): void => {
  const near = control.closest<HTMLElement>("[tabindex], summary");
  if (near) {
    near.focus(QUIETLY);
    return;
  }
  // Taken and dropped: WebKit keeps the focus in a frame that is only blurred.
  control.tabIndex = -1;
  control.focus(QUIETLY);
  control.blur();
  control.removeAttribute("tabindex");
};

interface Click {
  readonly control: Element;
  readonly target: EventTarget | null;
  readonly event: MouseEvent;
}

const controlOf = (event: MouseEvent): HTMLElement | null => {
  const near = (event.target as Element).closest?.<HTMLElement>(`${PRESSED}, ${LEFT_ALONE}`);
  if (!near || near.matches(LEFT_ALONE) || near.closest("[draggable='true']")) return null;
  return near;
};

const nap = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

const hasTheKeys = (frame: HTMLIFrameElement): boolean => {
  const page = frame.ownerDocument;
  if (page.activeElement !== frame) return false;
  const around = page.defaultView?.frameElement as HTMLIFrameElement | null | undefined;
  return !around || hasTheKeys(around);
};

const caughtUp = async (bridge: Bridge, atLeast: number): Promise<void> => {
  const until = performance.now() + HELD_AT_MOST_MS;
  for (let asks = 1; ; asks += 1) {
    const asked = performance.now();
    const answer = bridge.call(PING_METHOD, {}, HELD_AT_MOST_MS).catch(() => undefined);
    await Promise.race([answer, nap(until - asked)]);
    const now = performance.now();
    const enough = asks >= atLeast && now - asked <= PROMPT_MS;
    if (enough || now + AGAIN_MS >= until) return;
    await nap(AGAIN_MS);
  }
};

// A click outside may take the focus before the frame gets to its last keys, which then land nowhere.
export function holdsClicks(
  frame: HTMLIFrameElement,
  bridge: Bridge,
  { clickAsksFrame, clickFocusesButton }: Pick<Abilities, "clickAsksFrame" | "clickFocusesButton">,
): () => void {
  let held: { control: HTMLElement; readonly clicks: Click[] } | undefined;

  const pressed = (event: MouseEvent) => {
    const control = event.button === 0 ? controlOf(event) : null;
    if (!control) return;
    if (held) {
      held.control = control;
      return event.preventDefault();
    }
    if (bridge.stopped || !bridge.heard || !hasTheKeys(frame)) return;
    event.preventDefault();
    const mine = { control, clicks: [] as Click[] };
    held = mine;
    const heldUp = performance.now() - event.timeStamp > PROMPT_MS;
    void caughtUp(bridge, heldUp ? 2 : clickAsksFrame).then(() => {
      held = undefined;
      if (hasTheKeys(frame)) {
        if (clickFocusesButton) mine.control.focus(QUIETLY);
        else focusesNearest(mine.control);
        if (hasTheKeys(frame)) frame.blur();
      }
      for (const { target, event } of mine.clicks) target?.dispatchEvent(event);
    });
  };
  const clicked = (event: MouseEvent) => {
    const control = held && !event.defaultPrevented ? controlOf(event) : null;
    if (!held || !control) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    // One for each control: whoever insists on a button that seems not to answer wants it once.
    if (held.clicks.some((one) => one.control === control)) return;
    held.clicks.push({ control, target: event.target, event: new MouseEvent(event.type, event) });
  };

  const windows = new Set([window, frame.ownerDocument.defaultView ?? window]);
  for (const one of windows) {
    one.addEventListener("mousedown", pressed, true);
    one.addEventListener("click", clicked, true);
  }
  return () => {
    for (const one of windows) {
      one.removeEventListener("mousedown", pressed, true);
      one.removeEventListener("click", clicked, true);
    }
  };
}
