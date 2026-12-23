import { type RefObject, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { Task } from "../core";

const SLIP = 5;
export const TRAY = "tray";

interface Asked {
  root: RefObject<HTMLElement | null>;
  onDrop: (task: string, where: string) => void;
  onOpen: (task: Task) => void;
  onCarrying?: (held: boolean) => void;
}

export interface Carrying {
  held: string | null;
  over: string | null;
}

const under = (x: number, y: number): string | null => {
  const spot = document.elementFromPoint(x, y);
  if (spot?.closest("[data-tray]")) return TRAY;
  return spot?.closest("[data-day]")?.getAttribute("data-day") ?? null;
};

export function useDealing({ root, onDrop, onOpen, onCarrying }: Asked) {
  const [held, setHeld] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const ghost = useRef<HTMLDivElement>(null);
  const at = useRef({ x: 0, y: 0 });
  const slid = useRef(false);
  const letGo = useRef<(() => void) | null>(null);
  const dropped = useRef(onDrop);

  useLayoutEffect(() => {
    dropped.current = onDrop;
  });

  const trail = () => {
    const one = ghost.current;
    if (one) one.style.transform = `translate3d(${at.current.x + 14}px, ${at.current.y + 10}px, 0)`;
  };

  useLayoutEffect(trail, [held]);

  useEffect(() => {
    onCarrying?.(held !== null);
  }, [held, onCarrying]);

  // A carry cut short by leaving the view must not keep the panel stepped aside.
  useEffect(() => () => onCarrying?.(false), [onCarrying]);
  useEffect(() => () => letGo.current?.(), []);

  // The window listens, not the card: a card redrawn elsewhere mid-carry would never hear the release.
  const press = (task: Task, e: React.PointerEvent) => {
    if (e.button !== 0) return;
    letGo.current?.();
    slid.current = false;
    const { pointerId, clientX, clientY } = e;
    let live = false;

    const move = (to: PointerEvent) => {
      if (to.pointerId !== pointerId) return;
      if (!live && Math.hypot(to.clientX - clientX, to.clientY - clientY) < SLIP) return;
      if (!live) root.current?.setPointerCapture?.(pointerId);
      live = true;
      at.current = { x: to.clientX, y: to.clientY };
      trail();
      setHeld(task.id);
      setOver(under(to.clientX, to.clientY));
    };
    const settle = () => {
      setTimeout(() => {
        slid.current = false;
      });
    };
    const up = (to: PointerEvent) => {
      if (to.pointerId !== pointerId) return;
      letGo.current?.();
      if (!live) return;
      slid.current = true;
      settle();
      const where = under(to.clientX, to.clientY);
      if (where) dropped.current(task.id, where);
    };
    const cancel = (to: PointerEvent) => {
      if (to.pointerId === pointerId) letGo.current?.();
    };
    const quit = (e: KeyboardEvent) => {
      if (!live || e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      letGo.current?.();
      slid.current = true;
      window.addEventListener("pointerup", settle, { once: true });
    };

    letGo.current = () => {
      letGo.current = null;
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("keydown", quit, true);
      setHeld(null);
      setOver(null);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", quit, true);
  };

  const carry = (task: Task) => ({
    onClick: () => {
      const wasSlid = slid.current;
      slid.current = false;
      if (!wasSlid) onOpen(task);
    },
    onPointerDown: (e: React.PointerEvent) => press(task, e),
  });

  return { held, over, ghost, carry };
}
