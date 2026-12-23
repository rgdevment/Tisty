import type { ReactNode, Ref } from "react";
import type { Icon } from "../icons";
import Glyph from "./Glyph";

export function Pill({
  tone,
  glyph,
  children,
}: Readonly<{ tone: string; glyph: Icon; children: string }>) {
  return (
    <span
      className={`inline-flex shrink-0 items-center gap-1 rounded-full px-2.5 py-0.5 text-[11.5px] ${tone}`}
    >
      <Glyph name={glyph} className="h-[12px] w-[12px]" />
      {children}
    </span>
  );
}

export function Action({
  glyph,
  label,
  disabled,
  expanded,
  opener,
  onClick,
}: Readonly<{
  glyph?: Icon;
  label: string;
  disabled?: boolean;
  expanded?: boolean;
  opener?: Ref<HTMLButtonElement>;
  onClick: () => void;
}>) {
  return (
    <button
      ref={opener}
      type="button"
      disabled={disabled}
      aria-expanded={expanded}
      onClick={onClick}
      className="flex items-center gap-1.5 rounded-md border border-line px-2.5 py-1 text-[12.5px] text-ink hover:bg-hover disabled:text-faint"
    >
      {glyph && <Glyph name={glyph} className="h-[13px] w-[13px]" />}
      {label}
    </button>
  );
}

export function Link({
  label,
  disabled,
  expanded,
  opener,
  onClick,
}: Readonly<{
  label: string;
  disabled?: boolean;
  expanded?: boolean;
  opener?: Ref<HTMLButtonElement>;
  onClick: () => void;
}>) {
  return (
    <button
      ref={opener}
      type="button"
      disabled={disabled}
      aria-expanded={expanded}
      onClick={onClick}
      className="text-accent hover:underline disabled:text-faint"
    >
      {label}
    </button>
  );
}

export function Notice({
  urgent,
  title,
  children,
}: Readonly<{
  urgent?: boolean;
  title: string;
  children?: ReactNode;
}>) {
  return (
    <div
      role={urgent ? "alert" : "status"}
      className="mt-3 flex gap-2 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5 text-[12.5px] text-hue-amber"
    >
      <Glyph name="alert" className="mt-0.5 h-[15px] w-[15px]" />
      <div className="min-w-0 flex-1">
        <p className="font-medium">{title}</p>
        {children}
      </div>
    </div>
  );
}

const TONE = { amber: "text-hue-amber", red: "text-hue-red" } as const;
export type Tone = keyof typeof TONE;

export function Fact({
  label,
  value,
  tone,
  small,
  opened,
  children,
}: Readonly<{
  label: string;
  value: string;
  tone?: Tone;
  small?: boolean;
  opened?: boolean;
  children?: ReactNode;
}>) {
  return (
    <div
      className={`flex items-baseline justify-between gap-4 py-1.5 ${opened ? "" : "border-b border-hair last:border-b-0"}`}
    >
      <dt className={`shrink-0 ${small ? "text-[11.5px] text-faint" : "text-soft"}`}>{label}</dt>
      <dd
        className={`m-0 flex min-w-0 flex-wrap items-baseline justify-end gap-x-2 text-right [overflow-wrap:anywhere] ${small ? "text-[11.5px] text-soft" : "text-ink"}`}
      >
        <span className={tone && TONE[tone]}>{value}</span>
        {children}
      </dd>
    </div>
  );
}

export function Chips({ names }: Readonly<{ names: readonly string[] }>) {
  return names.map((one) => (
    <span key={one} className="rounded-md bg-hover px-1.5 py-0.5 text-[11.5px] text-ink">
      {one}
    </span>
  ));
}
