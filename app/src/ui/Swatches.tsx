import type { ReactNode } from "react";

export interface Swatch<T extends string> {
  value: T;
  name: string;
  drawn: ReactNode;
}

/** One choice among a few, each shown as a small drawing with its name under it. */
export function Swatches<T extends string>({
  label,
  name,
  swatches,
  chosen,
  disabled,
  onChoose,
}: {
  label: string;
  name: string;
  swatches: readonly Swatch<T>[];
  chosen: T;
  disabled?: boolean;
  onChoose: (value: T) => void;
}) {
  return (
    <span role="radiogroup" aria-label={label} className="flex gap-3">
      {swatches.map((one) => (
        <label
          key={one.value}
          className="group flex cursor-pointer flex-col items-center gap-1.5 rounded-[10px] p-1 text-[11.5px] text-soft has-checked:font-semibold has-checked:text-ink has-disabled:cursor-default has-disabled:opacity-60"
        >
          <input
            type="radio"
            name={name}
            value={one.value}
            checked={chosen === one.value}
            disabled={disabled}
            onChange={() => onChoose(one.value)}
            className="sr-only"
          />
          {one.drawn}
          {one.name}
        </label>
      ))}
    </span>
  );
}
