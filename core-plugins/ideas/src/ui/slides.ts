const SLIDES_FOR_MS = 220;

/** Slides to its new place each note of the wall that changed it, when their order did. */
export function sliding(): (wall: Element, order: string) => void {
  let were = new Map<string, DOMRect>();
  let last = "";
  return (wall, order) => {
    if (order === last) return;
    last = order;
    if (!order) return;
    const still = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? true;
    const now = new Map<string, DOMRect>();
    for (const one of wall.querySelectorAll<HTMLElement>("[data-key]")) {
      const key = one.dataset.key ?? "";
      const box = one.getBoundingClientRect();
      const was = were.get(key);
      const dx = was ? was.left - box.left : 0;
      const dy = was ? was.top - box.top : 0;
      if (!still && (dx || dy))
        one.animate?.([{ transform: `translate(${dx}px, ${dy}px)` }, { transform: "none" }], {
          duration: SLIDES_FOR_MS,
          easing: "ease-out",
        });
      now.set(key, box);
    }
    were = now;
  };
}
