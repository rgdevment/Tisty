import type { ButtonHTMLAttributes } from "react";
import Glyph from "./Glyph";

type At = { x: number; y: number };

interface Props {
  row: ButtonHTMLAttributes<HTMLButtonElement>;
  name: string;
  /// What it says to whoever cannot see it, when its name is not enough.
  said?: string;
  glyph: string;
  glyphLook: string;
  markLook: string;
  look: string;
  onOpen?: () => void;
  onMenu?: (at: At) => void;
  onWalk: (by: number) => void;
}

/// A row of the sidebar for something not made yet, which opening it makes.
export default function TreeStandIn({
  row,
  name,
  said,
  glyph,
  glyphLook,
  markLook,
  look,
  onOpen,
  onMenu,
  onWalk,
}: Readonly<Props>) {
  return (
    <li className="relative">
      <div
        className="group/row relative flex items-center rounded-md has-[:focus-visible]:bg-hover"
        onContextMenu={(e) => {
          if (!onMenu) return;
          e.preventDefault();
          onMenu({ x: e.clientX, y: e.clientY });
        }}
      >
        <span
          aria-hidden="true"
          className={`ml-2 grid h-5 w-[18px] shrink-0 place-items-center ${markLook}`}
        >
          <Glyph name={glyph} className={glyphLook} />
        </span>
        <button
          type="button"
          {...row}
          onKeyDown={(e) => {
            if (onMenu && (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10"))) {
              e.preventDefault();
              const box = e.currentTarget.getBoundingClientRect();
              return onMenu({ x: box.left + 24, y: box.bottom });
            }
            if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
            e.preventDefault();
            onWalk(e.key === "ArrowDown" ? 1 : -1);
          }}
          aria-keyshortcuts={onMenu ? "Shift+F10" : undefined}
          onClick={onOpen}
          aria-label={said}
          className={`flex min-w-0 flex-1 items-center gap-1.5 py-1 pl-1.5 text-left text-[13px] ${look}`}
        >
          <span className="truncate">{name}</span>
        </button>
      </div>
    </li>
  );
}
