import type { HTMLAttributes, KeyboardEvent, ReactNode } from "react";
import { fill, t, type Word } from "../locales";
import type { RowOf } from "./AgentGroupRows";
import Glyph from "./Glyph";

export interface Sections {
  shut: (key: string) => boolean;
  turn: (key: string) => void;
}

export const sectionKey = (scope: string, name: string): string => `section:${scope}:${name}`;

export default function TreeSection({
  id,
  label,
  named = label ? t(label) : "",
  depth,
  step,
  add,
  rowOf,
  sections,
  drop,
  children,
}: Readonly<{
  id: string;
  label?: Word;
  /// The words of the plugin that put it there, in place of `label`.
  named?: string;
  depth: number;
  step: number;
  add?: ReactNode;
  rowOf: RowOf;
  sections: Sections;
  drop?: HTMLAttributes<HTMLDivElement>;
  children?: ReactNode;
}>) {
  const closed = sections.shut(id);
  const holds = `holds-${id}`;
  const row = rowOf(id);
  const keyed = (e: KeyboardEvent<HTMLButtonElement>) => {
    if ((e.key === "ArrowLeft" && !closed) || (e.key === "ArrowRight" && closed)) {
      e.preventDefault();
      return sections.turn(id);
    }
    row.onKeyDown?.(e);
  };
  return (
    <li className="relative">
      <div
        {...drop}
        className={`group/row flex items-center rounded-md has-[:focus-visible]:bg-hover ${drop?.className ?? ""}`}
      >
        <button
          type="button"
          {...row}
          onKeyDown={keyed}
          onClick={() => sections.turn(id)}
          aria-expanded={!closed}
          aria-controls={holds}
          aria-label={fill(closed ? "openFolder" : "closeFolder", named)}
          className="flex min-w-0 flex-1 items-center gap-1 pt-1.5 pb-0.5 text-left text-[10.5px] font-semibold tracking-[0.06em] text-faint uppercase hover:text-ink"
          style={{ paddingLeft: `${8 + depth * step + 4}px` }}
        >
          <Glyph
            name="chevron"
            className={`h-[10px] w-[10px] shrink-0 transition-transform motion-reduce:transition-none ${
              closed ? "-rotate-90" : ""
            }`}
          />
          <span className="truncate">{named}</span>
        </button>
        {add && (
          <span className="contents" onClickCapture={() => closed && sections.turn(id)}>
            {add}
          </span>
        )}
      </div>
      {!closed && <ul id={holds}>{children}</ul>}
    </li>
  );
}
