import assert from "node:assert/strict";
import { test } from "node:test";
import { isDrawable, LONGEST_SOURCE } from "../../src/core/drawable.ts";
import { stepsBroken } from "../../src/core/journey.ts";
import { mermaidSettings } from "../../src/core/mermaid-settings.ts";
import { readable } from "../../src/core/readable.ts";
import { WAYS } from "../../src/core/ways.ts";

const HEAD = "sequenceDiagram\n  A->>B: ";

test("words of up to 32 KB are drawn, and not one character more", () => {
  assert.equal(LONGEST_SOURCE, 32 * 1024);
  const long = (size: number) => HEAD + "x".repeat(size - HEAD.length);
  assert.equal(isDrawable(long(32 * 1024)), true);
  assert.equal(isDrawable(long(32 * 1024 + 1)), false);
});

test("a thousand lines and links together are drawn, and not one more", () => {
  const lines = (count: number) => Array.from({ length: count }, () => "a").join("\n");
  assert.equal(isDrawable(lines(1_000)), true);
  assert.equal(isDrawable(lines(1_001)), false);
  for (const link of ["--", "==", "-.", "->"]) {
    assert.equal(isDrawable(link.repeat(999)), true, link);
    assert.equal(isDrawable(link.repeat(1_000)), false, link);
  }
});

test("empty words draw nothing", () => {
  assert.equal(isDrawable(""), false);
  assert.equal(isDrawable(" \n\t "), false);
});

test("Mermaid draws strictly, with no HTML, in the theme and font asked", () => {
  const light = mermaidSettings(false, "Inter");
  const dark = mermaidSettings(true, "Inter");
  for (const one of [light, dark]) {
    assert.equal(one.startOnLoad, false);
    assert.equal(one.securityLevel, "strict");
    assert.equal(one.suppressErrorRendering, true);
    assert.equal(one.maxTextSize, 32 * 1024);
    assert.equal(one.htmlLabels, false);
    assert.equal(one.flowchart.htmlLabels, false);
    assert.equal(one.fontFamily, "Inter");
  }
  assert.deepEqual([light.theme, light.darkMode], ["default", false]);
  assert.deepEqual([dark.theme, dark.darkMode], ["dark", true]);
});

test("a journey writes its words as text, with no HTML that would have the picture turned away", () => {
  assert.equal(mermaidSettings(false, "x").journey.textPlacement, "tspan");
});

test("a pie and its bars are painted to be told apart on light and on dark", () => {
  const light = mermaidSettings(false, "x").themeVariables as Record<string, unknown>;
  const dark = mermaidSettings(true, "x").themeVariables as Record<string, unknown>;
  for (const one of [light, dark]) {
    const slices = Array.from({ length: 12 }, (_, at) => one[`pie${at + 1}`]);
    assert.equal(new Set(slices).size, 12);
    assert.deepEqual(one.xyChart, {
      plotColorPalette: slices.join(","),
      dataLabelColor: one.pieSectionTextColor,
    });
  }
  assert.notEqual(light.pie1, dark.pie1);
  assert.equal(light.pieOpacity, "1");
  assert.equal(dark.pieOpacity, undefined);
});

test("a drawing keeps its own size in the page's words, and is never shrunk to a room", () => {
  assert.equal(
    readable('<svg style="max-width: 160px" viewBox="0 0 320 80"></svg>', 16),
    '<svg style="--diagram-wide:20em" viewBox="0 0 320 80"></svg>',
  );
  assert.equal(
    readable('<svg viewBox="0 0 100 80"></svg>', 13),
    '<svg style="--diagram-wide:7.69em" viewBox="0 0 100 80"></svg>',
  );
  for (const as of ["<svg></svg>", '<svg viewBox="0 0 0 5"></svg>', "<p>no</p>"])
    assert.equal(readable(as, 16), as);
});

test("a diagram leaves as six images, on a ground except the clear one and the SVG", () => {
  assert.deepEqual(
    Object.entries(WAYS).map(([name, { kind, dark, ground }]) => [name, kind, dark, ground]),
    [
      ["pngClear", "png", false, false],
      ["pngLight", "png", false, true],
      ["pngDark", "png", true, true],
      ["jpgLight", "jpg", false, true],
      ["jpgDark", "jpg", true, true],
      ["svg", "svg", false, false],
    ],
  );
});

test("a journey's long step names are broken, its titles and other diagrams left as written", () => {
  const source =
    "journey\n  title Un dia muy largo de verdad\n  section La salida de la casa\n    Comprar el pasaje de vuelta: 3: Ana\n    Comer: 5: Ana";

  assert.equal(
    stepsBroken(source),
    "journey\n  title Un dia muy largo de verdad\n  section La salida de la casa\n    Comprar el pasaje<br>de vuelta: 3: Ana\n    Comer: 5: Ana",
  );
  const other = "gantt\n    Comprar el pasaje de vuelta :a1, 3d";
  assert.equal(stepsBroken(other), other);
});
