import "./page.css";
import type { BlockDrawArgs, Drawing } from "tisty-api";
import { draws, hello, onLook } from "./bridge";
import { drawing } from "./drawing";
import { wear } from "./look";

// Read across its whole span on a canvas of its own size, so it fits a narrower room instead of hiding its end.
const WHOLE = /^(?:gantt|xychart|radar|sankey|pie|quadrantChart)$/;

// The drawing at its own size, and how wide it is in the page's letters.
const measured = (svg: string): Drawing => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
  const [, , wide, tall] = (read.getAttribute("viewBox") ?? "").split(/[\s,]+/).map(Number);
  if (!(wide > 0 && tall > 0)) return { svg };
  read.setAttribute("width", String(wide));
  read.setAttribute("height", String(tall));
  const letters = Number(/--diagram-wide:([\d.]+)em/.exec(svg)?.[1] ?? 0);
  return {
    svg: new XMLSerializer().serializeToString(read),
    ...(letters > 0 ? { letters } : {}),
    whole: WHOLE.test(read.getAttribute("aria-roledescription") ?? ""),
  };
};

const pictured = async ({ source, dark }: BlockDrawArgs) => {
  const svg = await drawing(source, dark);
  if (!svg) throw new Error("unreadable");
  return measured(svg);
};

draws(async (asked) => {
  await hello();
  return pictured(asked);
});
onLook(wear);
void hello().then(({ look }) => wear(look));
