import { drawn } from "../../sdk/draw.ts";
import type { Bar } from "../core/hook-meter.ts";

const STEP = 4;
const WIDE = 3;
const TOP = 5;
const TALL = 18;
const FLOOR = TOP + TALL;
const LEAST = 1.5;
const EMPTY = 0.75;

const toneOf = ({ calls, unchecked }: Bar): string => {
  if (calls === 0) return "none";
  return unchecked > 0 ? "amber" : "";
};

function bar(one: Bar, at: number, most: number): SVGElement {
  const x = at * STEP;
  const high = one.calls > 0 ? Math.max(LEAST, (one.calls / most) * TALL) : EMPTY;
  const shapes = [
    drawn("rect", {
      x: String(x),
      y: String(FLOOR - high),
      width: String(WIDE),
      height: String(high),
      rx: "0.5",
      class: toneOf(one),
    }),
  ];
  const starts = drawn("line", {
    x1: String(x - 0.5),
    x2: String(x - 0.5),
    y1: String(TOP - 1),
    y2: String(FLOOR),
  });
  const acted = drawn("circle", {
    cx: String(x + WIDE / 2),
    cy: String(Math.max(1.5, FLOOR - high - 2.5)),
    r: "1.1",
  });
  return drawn(
    "g",
    {},
    ...(one.starts ? [starts] : []),
    ...shapes,
    ...(one.acted > 0 ? [acted] : []),
  );
}

/** The calls of each day, one bar beside another. */
export function sparkline(bars: readonly Bar[], label: string): SVGSVGElement {
  const most = Math.max(1, ...bars.map((one) => one.calls));
  const wide = bars.length * STEP - (STEP - WIDE);
  return drawn(
    "svg",
    {
      role: "img",
      "aria-label": label,
      width: String(wide),
      height: String(FLOOR),
      viewBox: `0 0 ${wide} ${FLOOR}`,
      class: "sparkline",
    },
    ...bars.map((one, at) => bar(one, at, most)),
  );
}
