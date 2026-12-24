import { drawn } from "../../sdk/draw.ts";

type Attributes = Readonly<Record<string, string>>;
interface Shape {
  readonly paths?: readonly string[];
  readonly circles?: readonly Attributes[];
  readonly boxes?: readonly Attributes[];
}

const DOT = { cy: "12", r: "1" };

const ICONS = {
  done: { circles: [{ cx: "12", cy: "12", r: "10" }], paths: ["m9 12 2 2 4-4"] },
  refresh: {
    paths: [
      "M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8",
      "M3 3v5h5",
      "M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16",
      "M16 16h5v5",
    ],
  },
  pause: {
    boxes: [
      { x: "14", y: "3", width: "5", height: "18", rx: "1" },
      { x: "5", y: "3", width: "5", height: "18", rx: "1" },
    ],
  },
  alert: {
    paths: [
      "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3",
      "M12 9v4",
      "M12 17h.01",
    ],
  },
  lock: {
    boxes: [{ x: "3", y: "11", width: "18", height: "11", rx: "2" }],
    paths: ["M7 11V7a5 5 0 0 1 10 0v4"],
  },
  copy: {
    boxes: [{ x: "8", y: "8", width: "14", height: "14", rx: "2" }],
    paths: ["M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"],
  },
  download: {
    paths: ["M12 15V3", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "m7 10 5 5 5-5"],
  },
  upload: {
    paths: ["M12 3v12", "m17 8-5-5-5 5", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"],
  },
  view: {
    paths: [
      "M21 17v2a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-2",
      "M21 7V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v2",
      "M18.944 12.33a1 1 0 0 0 0-.66 7.5 7.5 0 0 0-13.888 0 1 1 0 0 0 0 .66 7.5 7.5 0 0 0 13.888 0",
    ],
    circles: [{ cx: "12", ...DOT }],
  },
  more: {
    circles: [
      { cx: "12", ...DOT },
      { cx: "19", ...DOT },
      { cx: "5", ...DOT },
    ],
  },
} as const satisfies Readonly<Record<string, Shape>>;

export type Icon = keyof typeof ICONS;

/** One of Lucide's icons, as tall as `size` pixels. */
export function glyph(name: Icon, size: number): SVGSVGElement {
  const { paths = [], circles = [], boxes = [] }: Shape = ICONS[name];
  const side = String(size);
  return drawn(
    "svg",
    { viewBox: "0 0 24 24", width: side, height: side, "aria-hidden": "true", class: "glyph" },
    ...boxes.map((one) => drawn("rect", one)),
    ...circles.map((one) => drawn("circle", one)),
    ...paths.map((d) => drawn("path", { d })),
  );
}
