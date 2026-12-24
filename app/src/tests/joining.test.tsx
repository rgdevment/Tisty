import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import Joining from "../ui/Joining";

it("draws a loose network, whose parts never close a shape", () => {
  const into = document.createElement("div");
  into.innerHTML = renderToStaticMarkup(<Joining />);
  const at = (one: Element, x: string, y: string) =>
    `${one.getAttribute(x)} ${one.getAttribute(y)}`;
  const parts = [...into.querySelectorAll("circle")].map((one) => at(one, "cx", "cy"));
  const links = [...into.querySelectorAll("line")];
  const reached = new Set([parts[0]]);
  for (const one of links) {
    expect(reached.has(at(one, "x1", "y1"))).toBe(true);
    expect(reached.has(at(one, "x2", "y2"))).toBe(false);
    reached.add(at(one, "x2", "y2"));
  }

  expect(links).toHaveLength(4);
  expect([...reached].sort()).toEqual([...parts].sort());
});
