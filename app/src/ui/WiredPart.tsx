import type { ReactNode } from "react";
import Glyph from "./Glyph";

export const GREEN = "border-hue-green/40 text-hue-green";
export const AMBER = "border-hue-amber/40 text-hue-amber";
export const PLAIN = "border-line text-soft";

export const seeButton = "shrink-0 text-[11.5px] text-accent hover:underline disabled:text-faint";

export function Pill({ dress, children }: Readonly<{ dress: string; children: ReactNode }>) {
  return (
    <span
      className={`shrink-0 rounded-full border px-2 py-0.5 text-[11.5px] whitespace-nowrap ${dress}`}
    >
      {children}
    </span>
  );
}

export default function WiredPart({
  glyph,
  title,
  said,
  pill,
  dress,
  act,
  children,
}: Readonly<{
  glyph: string;
  title: string;
  said?: ReactNode;
  pill?: string;
  dress?: string;
  act?: ReactNode;
  children?: ReactNode;
}>) {
  return (
    <li className="flex items-start gap-2.5 border-b border-hair py-2 text-[12.5px] last:border-b-0">
      <Glyph name={glyph} className="mt-0.5 h-[13px] w-[13px] shrink-0 text-soft" />
      <span className="min-w-0 flex-1">
        <span className="block font-semibold">{title}</span>
        {said && (
          <span className="mt-px block text-[11.5px] text-soft [overflow-wrap:anywhere]">
            {said}
          </span>
        )}
        {children}
      </span>
      {act}
      {pill && <Pill dress={dress ?? PLAIN}>{pill}</Pill>}
    </li>
  );
}
