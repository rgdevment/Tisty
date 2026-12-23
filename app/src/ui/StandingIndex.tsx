import { useEffect, useRef, useState } from "react";
import type { Head, Panel } from "tisty-editor/read";
import SidePanels from "./SidePanels";
import { headStoodUnder, pageOnShow } from "./Tongues";

const JUMP_MS = 1000;
const EDGE = 8;

// The panel is left alone while the pointer or the keyboard is in it, and where it was rolled past the index.
const broughtInSight = (row: Element) => {
  const box = row.closest(".scroller");
  const at = row.getBoundingClientRect();
  if (!box || at.height === 0 || box.matches(":hover") || box.querySelector(":focus-visible"))
    return;
  const seen = box.getBoundingClientRect();
  const index = row.parentElement?.getBoundingClientRect() ?? at;
  if (index.bottom <= seen.top || index.top >= seen.bottom) return;
  if (at.top < seen.top + EDGE) box.scrollTop -= seen.top + EDGE - at.top;
  else if (at.bottom > seen.bottom - EDGE) box.scrollTop += at.bottom + EDGE - seen.bottom;
};

const standing = (): number | null => {
  const at = headStoodUnder();
  return at === null ? null : Math.max(0, at);
};

/** The index, with the heading the reader stands under marked as the page moves. */
export default function StandingIndex({
  heads,
  panels,
}: Readonly<{ heads: readonly Head[]; panels: readonly Panel[] }>) {
  const held = useRef<HTMLDivElement>(null);
  const jumped = useRef(Number.NEGATIVE_INFINITY);
  const [here, setHere] = useState<number | null>(null);

  useEffect(() => {
    let waiting = 0;
    const look = () => {
      waiting = 0;
      // A heading near the end never reaches the top, so the one just picked stays marked where it landed.
      if (performance.now() - jumped.current > JUMP_MS) setHere(standing());
    };
    const moved = () => {
      waiting ||= requestAnimationFrame(look);
    };
    // A page as tall as its frame moves inside it, out of this document's hearing, and each load brings another.
    let page: Document | null = null;
    const follow = () => {
      page?.removeEventListener("scroll", moved);
      page = pageOnShow();
      page?.addEventListener("scroll", moved, { passive: true });
      moved();
    };
    follow();
    document.addEventListener("load", follow, { capture: true });
    document.addEventListener("scroll", moved, { capture: true, passive: true });
    return () => {
      cancelAnimationFrame(waiting);
      page?.removeEventListener("scroll", moved);
      document.removeEventListener("load", follow, { capture: true });
      document.removeEventListener("scroll", moved, { capture: true });
    };
  }, [heads]);

  useEffect(() => {
    held.current?.querySelectorAll(HEADINGS).forEach((one, n) => {
      if (n === here) one.setAttribute("aria-current", "location");
      else one.removeAttribute("aria-current");
    });
  }, [here, panels]);

  useEffect(() => {
    const row = here === null ? undefined : held.current?.querySelectorAll(HEADINGS)[here];
    if (row) broughtInSight(row);
  }, [here]);

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only hears which heading its buttons go to
    // biome-ignore lint/a11y/useKeyWithClickEvents: a key pressed on a button arrives as its click
    <div
      ref={held}
      onClick={(event) => {
        const go = (event.target as Element).closest(HEADINGS);
        if (!go) return;
        jumped.current = performance.now();
        setHere([...event.currentTarget.querySelectorAll(HEADINGS)].indexOf(go));
      }}
    >
      <SidePanels panels={panels} />
    </div>
  );
}

const HEADINGS = ".side-index > .side-go:not(.is-page)";
