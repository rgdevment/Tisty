import { platform } from "tisty-platform";
import { t } from "../locales";

export type Turning = "show" | "hide" | "close";

const SAID = { show: "asideShow", hide: "asideHide", close: "closePanel" } as const;

// Laid by the window as its own buttons are, beside them where they sit at the top right.
const PLACED = platform.chrome.buttons === "caption" ? "right-[124px]" : "right-5";

export default function SideTurn({
  does,
  onTurn,
  className = "flex",
}: Readonly<{ does: Turning; onTurn: () => void; className?: string }>) {
  const said = t(SAID[does]);
  return (
    <button
      type="button"
      data-side-turn=""
      onClick={onTurn}
      aria-label={said}
      aria-keyshortcuts={does === "close" ? "Escape" : undefined}
      title={said}
      className={`fixed top-3.5 z-30 h-7 w-8 items-center justify-center rounded-md text-soft hover:bg-hover hover:text-ink ${PLACED} ${className}`}
    >
      <svg
        viewBox="0 0 24 24"
        aria-hidden="true"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.7}
        strokeLinecap="round"
        strokeLinejoin="round"
        className="size-[17px]"
      >
        <rect x="3.5" y="4.5" width="17" height="15" rx="3.5" />
        <path d="M14.5 4.5v15" />
      </svg>
    </button>
  );
}
