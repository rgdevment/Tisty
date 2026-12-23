import { useEffect, useRef, useState } from "react";

interface Lifted {
  readonly from: number;
  readonly x: number;
  readonly y: number;
  readonly dx: number;
  readonly dy: number;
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

export function useLift(moved: (from: number, to: number) => void) {
  const [lifted, setLifted] = useState<Lifted | null>(null);
  const held = useRef(lifted);
  held.current = lifted;
  const settle = useRef(moved);
  settle.current = moved;
  const lifting = lifted !== null;
  useEffect(() => {
    if (!lifting) return;
    const drop = () => {
      const was = held.current;
      setLifted(null);
      if (was && was.over !== null && Math.hypot(was.dx, was.dy) > LIFTS_PAST)
        settle.current(was.from, was.over);
    };
    const cancel = () => setLifted(null);
    const follow = (event: PointerEvent) => {
      const was = held.current;
      if (!was) return;
      // A button let go outside the frame sends no pointerup; it comes back with none held.
      if (event.buttons === 0) return drop();
      setLifted({
        ...was,
        dx: event.clientX - was.x,
        dy: event.clientY - was.y,
        over: nearest(event.clientX, event.clientY, was.from),
      });
    };
    window.addEventListener("pointermove", follow);
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("blur", cancel);
    return () => {
      window.removeEventListener("pointermove", follow);
      window.removeEventListener("pointerup", drop);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("blur", cancel);
    };
  }, [lifting]);
  const lift = (from: number, x: number, y: number) =>
    setLifted({ from, x, y, dx: 0, dy: 0, over: null });
  return { lifted, lift };
}
