import { drawn } from "../../sdk/draw.ts";

let pins = 0;

const shade = (mix: string) => `color-mix(in srgb, var(--pin), ${mix})`;

function stop(offset: string, color: string) {
  const one = drawn("stop", { offset });
  one.style.setProperty("stop-color", color);
  return one;
}

export function pin(): SVGElement {
  pins += 1;
  const [cap, neck] = [`pin-${pins}-cap`, `pin-${pins}-neck`];
  return drawn(
    "svg",
    { viewBox: "0 0 24 44", "aria-hidden": "true", class: "pin" },
    drawn(
      "defs",
      {},
      drawn(
        "radialGradient",
        { id: cap, cx: "0.35", cy: "0.3", r: "0.8" },
        stop("0", shade("white 45%")),
        stop("0.45", "var(--pin)"),
        stop("1", shade("black 45%")),
      ),
      drawn(
        "linearGradient",
        { id: neck, x1: "0", x2: "1" },
        stop("0", shade("black 35%")),
        stop("0.35", shade("white 25%")),
        stop("1", shade("black 45%")),
      ),
    ),
    drawn("line", { x1: "12", y1: "30", x2: "14.5", y2: "43", class: "needle" }),
    drawn("ellipse", { cx: "12", cy: "28.5", rx: "9", ry: "3.6", fill: `url(#${cap})` }),
    drawn("path", { d: "M8 9 L16 9 L14.2 27 L9.8 27 Z", fill: `url(#${neck})` }),
    drawn("ellipse", { cx: "12", cy: "8", rx: "8", ry: "6.5", fill: `url(#${cap})` }),
    drawn("ellipse", {
      cx: "9.5",
      cy: "5.5",
      rx: "2.6",
      ry: "1.6",
      fill: "white",
      opacity: "0.6",
    }),
  );
}
