import { type RefObject, useLayoutEffect, useRef } from "react";

const SLIDES_FOR_MS = 220;

export function useSlides(wall: RefObject<HTMLUListElement | null>, order: string) {
  const were = useRef(new Map<string, DOMRect>());
  useLayoutEffect(() => {
    if (!order) return;
    const still = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? true;
    const now = new Map<string, DOMRect>();
    for (const one of wall.current?.querySelectorAll<HTMLElement>("[data-key]") ?? []) {
      const key = one.dataset.key ?? "";
      const box = one.getBoundingClientRect();
      const was = were.current.get(key);
      const dx = was ? was.left - box.left : 0;
      const dy = was ? was.top - box.top : 0;
      if (!still && (dx || dy))
        one.animate?.([{ transform: `translate(${dx}px, ${dy}px)` }, { transform: "none" }], {
          duration: SLIDES_FOR_MS,
          easing: "ease-out",
        });
      now.set(key, box);
    }
    were.current = now;
  }, [order, wall]);
}
