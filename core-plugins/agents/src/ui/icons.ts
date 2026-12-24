import { drawn, icon } from "../../sdk/draw.ts";

const side = (one: SVGSVGElement, size: number) => {
  one.setAttribute("width", String(size));
  one.setAttribute("height", String(size));
  return one;
};
const circle = (cx: string, r = "1") => drawn("circle", { cx, cy: "12", r });
const box = (x: string, y: string, width: string, height: string, rx: string) =>
  drawn("rect", { x, y, width, height, rx });

const ICONS = {
  done: () => icon(circle("12", "10"), "m9 12 2 2 4-4"),
  refresh: () =>
    icon(
      "M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8",
      "M3 3v5h5",
      "M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16",
      "M16 16h5v5",
    ),
  pause: () => icon(box("14", "3", "5", "18", "1"), box("5", "3", "5", "18", "1")),
  alert: () =>
    icon(
      "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3",
      "M12 9v4",
      "M12 17h.01",
    ),
  lock: () => icon(box("3", "11", "18", "11", "2"), "M7 11V7a5 5 0 0 1 10 0v4"),
  copy: () =>
    icon(box("8", "8", "14", "14", "2"), "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"),
  download: () => icon("M12 15V3", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "m7 10 5 5 5-5"),
  upload: () => icon("M12 3v12", "m17 8-5-5-5 5", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
  view: () =>
    icon(
      circle("12"),
      "M21 17v2a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-2",
      "M21 7V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v2",
      "M18.944 12.33a1 1 0 0 0 0-.66 7.5 7.5 0 0 0-13.888 0 1 1 0 0 0 0 .66 7.5 7.5 0 0 0 13.888 0",
    ),
  more: () => icon(circle("12"), circle("19"), circle("5")),
} as const;

export type Icon = keyof typeof ICONS;

/** One of Lucide's icons, as tall as `size` pixels. */
export const glyph = (name: Icon, size: number): SVGSVGElement => side(ICONS[name](), size);
