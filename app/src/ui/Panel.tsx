import type { KeyboardEvent, ReactNode, Ref } from "react";
import { t } from "../locales";

interface Props {
  label: string;
  apart?: string;
  held: Ref<HTMLElement>;
  onKeyDown: (event: KeyboardEvent) => void;
  onExpand?: () => void;
  footer: ReactNode;
  children: ReactNode;
}

export default function Panel({
  label,
  apart,
  held,
  onKeyDown,
  onExpand,
  footer,
  children,
}: Props) {
  return (
    <aside
      ref={held}
      tabIndex={-1}
      onKeyDown={onKeyDown}
      aria-label={label}
      className={`side-task absolute top-[50px] z-20 flex max-h-[calc(100%-62px)] w-[380px] flex-col overflow-hidden rounded-[10px] bg-sheet [&_.gutter]:px-0 outline-none ${apart ?? "right-3"}`}
    >
      <div className="flex items-center px-3 pt-2.5 text-[13px] text-faint">
        <button
          type="button"
          onClick={onExpand}
          className="flex h-6 items-center gap-1.5 rounded-md px-2 text-accent hover:bg-hover"
        >
          <span aria-hidden="true">⤢</span>
          {t("expand")}
        </button>
      </div>
      <div className="scroller min-h-0 flex-auto pt-1.5 pb-7 [&>*:not(.task-words)]:px-5">
        {children}
      </div>
      {footer}
    </aside>
  );
}
