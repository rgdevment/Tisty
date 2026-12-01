import type { KeyboardEvent, ReactNode } from "react";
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
  depth,
  step,
  add,
  rowOf,
  sections,
  children,
}: Readonly<{
  id: string;
  label: Word;
  depth: number;
  step: number;
  add?: ReactNode;
  rowOf: RowOf;
  sections: Sections;
  children?: ReactNode;
}>) {
  const closed = sections.shut(id);
  const named = t(label);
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
      <div className="group/row flex items-center rounded-md has-[:focus-visible]:bg-hover">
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
