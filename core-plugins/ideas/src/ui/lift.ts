export interface Lifted {
  readonly from: number;
  readonly dx: number;
  readonly dy: number;
  /** The one it is held over, or null. */
  readonly over: number | null;
}

const LIFTS_PAST = 6;
const REACH = 260;

function nearest(x: number, y: number, from: number): number | null {
  let best: { at: number; far: number } | null = null;
  for (const one of document.querySelectorAll<HTMLElement>("[data-shown]")) {
    const at = Number(one.dataset.shown);
    if (at === from) continue;
    const box = one.getBoundingClientRect();
    const far = Math.hypot(box.left + box.width / 2 - x, box.top + box.height / 2 - y);
    if (far <= REACH && (!best || far < best.far)) best = { at, far };
  }
  return best?.at ?? null;
}

/** Follows the pointer from where it took a note until it lets go of it. */
export function lifting(
  shown: (lifted: Lifted | null) => void,
  moved: (from: number, to: number) => void,
): (from: number, x: number, y: number) => void {
  let letGo = () => {};
  return (from, x, y) => {
    letGo();
    let held: Lifted = { from, dx: 0, dy: 0, over: null };
    const watch = new AbortController();
    const cancel = () => {
      watch.abort();
      shown(null);
    };
    const drop = () => {
      cancel();
      if (held.over !== null && Math.hypot(held.dx, held.dy) > LIFTS_PAST) moved(from, held.over);
    };
    const follow = ({ buttons, clientX, clientY }: PointerEvent) => {
      // A button let go outside the frame sends no pointerup; it comes back with none held.
      if (buttons === 0) return drop();
      held = { from, dx: clientX - x, dy: clientY - y, over: nearest(clientX, clientY, from) };
      shown(held);
    };
    const { signal } = watch;
    window.addEventListener("pointermove", follow, { signal });
    window.addEventListener("pointerup", drop, { signal });
    window.addEventListener("pointercancel", cancel, { signal });
    window.addEventListener("blur", cancel, { signal });
    letGo = cancel;
    shown(held);
  };
}
