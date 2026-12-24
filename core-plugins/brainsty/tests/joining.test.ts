import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { expect, it } from "vitest";
import { joining } from "../src/ui/joining.ts";

const APP = resolve(import.meta.dirname, "../../../app/src");

const drawingOf = (markup: string) => {
  const into = document.createElement("div");
  into.innerHTML = markup;
  return [...into.querySelectorAll("*")].map((one) => [
    one.tagName,
    one.tagName === "style" ? one.textContent : null,
    one
      .getAttributeNames()
      .sort()
      .map((name) => [
        name,
        one
          .getAttribute(name)
          ?.replace(/[;\s]/g, "")
          .replace(/[\d.]+(?=s$)/, (all) => Number(all).toFixed(2)),
      ]),
  ]);
};

it("waits with the drawing Tisty shows over it, so letting go of the view changes nothing", async () => {
  const ofTheApp = createRequire(join(APP, "main.tsx"));
  const { renderToStaticMarkup } = ofTheApp("react-dom/server");
  const { default: Joining } = await import(join(APP, "ui/Joining.tsx"));

  expect(drawingOf(joining().outerHTML)).toEqual(
    drawingOf(renderToStaticMarkup(ofTheApp("react").createElement(Joining))),
  );
});
