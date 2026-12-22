import { type RefObject, useEffect, useState } from "react";

// Whether what stands at the end of a text was on screen at any time, however the person got there. It holds for that
// `text` alone, and where nothing can tell, the end counts as not seen.
export function useSeenToEnd(end: RefObject<HTMLElement | null>, text: object): boolean {
  const [seen, setSeen] = useState<object>();
  useEffect(() => {
    const at = end.current;
    if (!at || typeof IntersectionObserver === "undefined") return;
    // Whole, so the last line of the text above it was on screen too.
    const watch = new IntersectionObserver(
      (all) => {
        if (all.some((one) => one.isIntersecting && one.intersectionRatio >= WHOLE)) setSeen(text);
      },
      { threshold: WHOLE },
    );
    watch.observe(at);
    return () => watch.disconnect();
  }, [end, text]);
  return seen === text;
}

// Short of 1: on a screen with a fractional scale a piece fully shown may measure a hair less.
const WHOLE = 0.9;
