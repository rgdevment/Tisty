import { drawn, made } from "../../sdk/draw.ts";

export interface Figure {
  readonly box: HTMLElement;
  /** Shows the drawing, or the code of words that draw none. */
  show(svg: string | null, source: string): void;
  /** What it shows, for Tisty to show large, or null when it shows code. */
  shot(dark: boolean): string | null;
}

interface Actions {
  press(clicks: 1 | 2): void;
}

// It lies on white where Tisty shows it large, so a dark drawing brings its sheet under it.
function shotOf(svg: SVGSVGElement, dark: boolean): string {
  const shot = svg.cloneNode(true) as SVGSVGElement;
  const [x, y, wide, tall] = (svg.getAttribute("viewBox") ?? "0 0 800 600").trim().split(/[\s,]+/);
  shot.setAttribute("width", wide);
  shot.setAttribute("height", tall);
  if (dark) {
    const ground = getComputedStyle(document.documentElement).getPropertyValue("--tisty-sheet");
    const fill = ground.trim() || "#232326";
    shot.prepend(drawn("rect", { x, y, width: wide, height: tall, fill }));
  }
  return new XMLSerializer().serializeToString(shot);
}

/** A diagram in its place, under the bar of its buttons. */
export function figureWith(bar: HTMLElement, { press }: Actions): Figure {
  const sheet = made("div", { className: "diagram-sheet" });
  const box = made("figure", { className: "diagram fresh" }, sheet, bar);
  // Tisty opens this page once the pointer is over it, so its buttons already come late and do not fade in that first time.
  document.documentElement.addEventListener("pointerleave", () => box.classList.remove("fresh"), {
    once: true,
  });
  sheet.addEventListener("click", (event) => {
    if (event.detail === 1 && getSelection()?.isCollapsed !== false) press(1);
  });
  sheet.addEventListener("dblclick", () => {
    getSelection()?.removeAllRanges();
    press(2);
  });
  return {
    box,
    show(svg, source) {
      box.classList.toggle("drawn", svg !== null);
      if (svg === null) sheet.replaceChildren(made("pre", {}, made("code", {}, source)));
      else sheet.innerHTML = svg;
    },
    shot(dark) {
      const svg = sheet.querySelector("svg");
      return svg && shotOf(svg, dark);
    },
  };
}
