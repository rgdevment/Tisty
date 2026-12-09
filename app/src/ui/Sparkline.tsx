import type { Bar } from "../hookMeter";

const STEP = 4;
const WIDE = 3;
const TOP = 5;
const TALL = 18;
const LEAST = 1.5;
const EMPTY = 0.75;

/// Thirty days of calls: amber where some went unchecked, a dot where it acted, a mark where this version starts.
export default function Sparkline({
  bars,
  label,
}: Readonly<{ bars: readonly Bar[]; label: string }>) {
  const most = Math.max(1, ...bars.map((one) => one.calls));
  const wide = bars.length * STEP - (STEP - WIDE);
  const floor = TOP + TALL;
  return (
    <svg
      role="img"
      aria-label={label}
      width={wide}
      height={floor}
      viewBox={`0 0 ${wide} ${floor}`}
      className="shrink-0 overflow-visible"
    >
      {bars.map((one, at) => {
        const x = at * STEP;
        const high = one.calls > 0 ? Math.max(LEAST, (one.calls / most) * TALL) : EMPTY;
        const tone =
          one.calls === 0 ? "text-hair" : one.unchecked > 0 ? "text-hue-amber" : "text-faint";
        return (
          <g key={one.day} data-day={one.day}>
            {one.starts && (
              <line
                x1={x - 0.5}
                x2={x - 0.5}
                y1={TOP - 1}
                y2={floor}
                stroke="currentColor"
                strokeWidth={1}
                className="text-accent"
                data-starts=""
              />
            )}
            <rect
              x={x}
              y={floor - high}
              width={WIDE}
              height={high}
              rx={0.5}
              fill="currentColor"
              className={tone}
            />
            {one.acted > 0 && (
              <circle
                cx={x + WIDE / 2}
                cy={Math.max(1.5, floor - high - 2.5)}
                r={1.1}
                fill="currentColor"
                className="text-ink"
                data-acted=""
              />
            )}
          </g>
        );
      })}
    </svg>
  );
}
