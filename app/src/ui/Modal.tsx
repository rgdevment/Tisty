import { createContext, useContext, useId, useRef } from "react";
import { t } from "../locales";
import Glyph from "./Glyph";
import { useHeldFocus } from "./heldFocus";

/** What goes under the title of every dialog drawn inside, whichever it is. */
export const UnderTitle = createContext<React.ReactNode>(null);

interface Props {
  title: string;
  wide?: boolean | "page";
  art?: React.ReactNode;
  onClose?: () => void;
  /** The button Enter presses when the dialog opens; the first one when none is named. */
  first?: React.RefObject<HTMLElement | null>;
  /** It comes up on its own: it opens at its title, so a key meant for what was there before presses no button. */
  uncalled?: boolean;
  /** An X beside the title, for a notice whose buttons all do something. */
  closable?: boolean;
  foot?: React.ReactNode;
  children: React.ReactNode;
}

export default function Modal({
  title,
  wide,
  art,
  onClose,
  closable,
  first,
  uncalled,
  foot,
  children,
}: Readonly<Props>) {
  const box = useRef<HTMLDivElement>(null);
  const heading = useId();
  const top = useRef<HTMLHeadingElement>(null);
  const under = useContext(UnderTitle);
  const beneath = useId();

  const { wrapped, held } = useHeldFocus(box, uncalled ? top : first);

  const kept = (event: React.KeyboardEvent) => {
    if (event.key === "Escape" && onClose) {
      event.preventDefault();
      onClose();
      return;
    }
    wrapped(event);
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby={heading}
      aria-describedby={under ? beneath : undefined}
      className="fixed inset-0 z-50 flex items-center justify-center bg-veil p-6"
      onKeyDown={kept}
      onBlur={held}
    >
      <div
        ref={box}
        className={`flex max-h-full w-full flex-col ${wide === "page" ? "max-w-4xl" : wide ? "max-w-lg" : "max-w-md"} overflow-hidden rounded-[10px] border border-hair bg-bg shadow-lift-tall`}
      >
        <div className="scroller min-h-0 p-6">
          {art}
          <div className="mb-3.5 flex items-start gap-3">
            <h2
              ref={top}
              id={heading}
              tabIndex={uncalled ? -1 : undefined}
              className={`flex-1 text-[21px] font-semibold outline-none ${art ? "text-center" : ""}`}
            >
              {title}
            </h2>
            {closable && onClose && (
              <button
                type="button"
                onClick={onClose}
                aria-label={t("close")}
                title={t("close")}
                className="grid size-7 shrink-0 place-items-center rounded-md text-faint hover:bg-hover hover:text-ink"
              >
                <Glyph name="close" className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
          {under && <div id={beneath}>{under}</div>}
          {children}
        </div>
        {foot && <div className="shrink-0 border-t border-hair px-6 py-3.5">{foot}</div>}
      </div>
    </div>
  );
}
