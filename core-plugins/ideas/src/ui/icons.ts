import { drawn } from "../../sdk/draw.ts";

const FILE = [
  "M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1",
  "M2 13h10",
  "m9 16 3-3-3-3",
];
const CHECK = ["M20 6 9 17l-5-5"];

const glyph = (paths: readonly string[]) => (): SVGElement =>
  drawn(
    "svg",
    { viewBox: "0 0 24 24", "aria-hidden": "true", class: "glyph" },
    ...paths.map((d) => drawn("path", { d })),
  );

export const fileGlyph = glyph(FILE);
export const checkGlyph = glyph(CHECK);
