import { drawn } from "../../sdk/draw.ts";

const PARTS = [
  [10, 34, 3],
  [30, 18, 4.5],
  [50, 30, 3.5],
  [74, 12, 3],
  [62, 45, 2.5],
] as const;

const LINKS = [
  [0, 1],
  [1, 2],
  [2, 3],
  [2, 4],
] as const;

const APART_S = 0.25;

const LOOK = `
.joining line {
  stroke: var(--tisty-accent);
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-dasharray: 1;
  opacity: 0.7;
}
.joining circle {
  fill: var(--tisty-accent);
}
@media (prefers-reduced-motion: no-preference) {
  .joining line {
    animation: joining-link 3s cubic-bezier(0.4, 0, 0.2, 1) infinite both;
  }
}
@keyframes joining-link {
  0% {
    stroke-dashoffset: 1;
    opacity: 0;
  }
  4% {
    opacity: 0.7;
  }
  22%,
  60% {
    stroke-dashoffset: 0;
    opacity: 0.7;
  }
  74%,
  100% {
    stroke-dashoffset: 0;
    opacity: 0;
  }
}
`;

const line = ([from, to]: (typeof LINKS)[number], at: number): SVGLineElement => {
  const [[x1, y1], [x2, y2]] = [PARTS[from], PARTS[to]];
  const one = drawn("line", {
    pathLength: "1",
    x1: `${x1}`,
    y1: `${y1}`,
    x2: `${x2}`,
    y2: `${y2}`,
  });
  one.style.animationDelay = `${at * APART_S}s`;
  return one;
};

/** Parts that join one after another and never close, for a wait whose end nobody knows: as Tisty draws it. */
export const joining = (): SVGSVGElement =>
  drawn(
    "svg",
    { class: "joining", viewBox: "0 0 84 52", width: "84", height: "52", "aria-hidden": "true" },
    drawn("style", {}, document.createTextNode(LOOK)),
    ...LINKS.map(line),
    ...PARTS.map(([cx, cy, r]) => drawn("circle", { cx: `${cx}`, cy: `${cy}`, r: `${r}` })),
  );
