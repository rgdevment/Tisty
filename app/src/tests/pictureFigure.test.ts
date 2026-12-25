import { describe, expect, it } from "vitest";
import { pictureFigure } from "../ui/pictureFigure";

const altOf = (svg: string): string | null | undefined => {
  document.body.innerHTML = '<figure class="code"><pre><code>x</code></pre></figure>';
  const code = document.querySelector("figure") as Element;
  return pictureFigure(code, { svg, title: "Diagram" }).querySelector("img")?.getAttribute("alt");
};

describe("a picture of a block, for whoever cannot see it", () => {
  it("tells the words drawn in it, each once and in their order", () => {
    const svg =
      '<svg xmlns="http://www.w3.org/2000/svg"><text>Start</text><text><tspan><tspan>Pay</tspan><tspan> now</tspan></tspan><tspan>or later</tspan></text><text> </text></svg>';
    expect(altOf(svg)).toBe("Diagram, Start, Pay now or later");
  });

  it("is called by its title alone when it draws no words", () => {
    expect(altOf('<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>')).toBe("Diagram");
    expect(altOf("not a drawing")).toBe("Diagram");
  });
});
