import { useEffect, useRef, useState } from "react";
import type { Head, Panel } from "tisty-editor/read";
import SidePanels from "./SidePanels";
import { headStoodUnder } from "./Tongues";

const JUMP_MS = 1000;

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
    moved();
    document.addEventListener("scroll", moved, { capture: true, passive: true });
    return () => {
      cancelAnimationFrame(waiting);
      document.removeEventListener("scroll", moved, { capture: true });
    };
  }, [heads]);

  useEffect(() => {
    held.current?.querySelectorAll(HEADINGS).forEach((one, n) => {
      if (n === here) one.setAttribute("aria-current", "location");
      else one.removeAttribute("aria-current");
    });
  }, [here, panels]);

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
