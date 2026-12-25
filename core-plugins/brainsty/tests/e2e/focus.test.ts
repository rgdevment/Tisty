import assert from "node:assert/strict";
import { test } from "node:test";
import type { Page } from "playwright-core";
import { type Opened, opened, settled, words } from "../brain.ts";

const STILL = { "tisty.brainstySpin": "off", "tisty.brainstyTravellers": "off" };
const SIDES = ["top", "right", "bottom", "left"] as const;

interface Stop {
  readonly name: string;
  readonly box: { x: number; y: number; width: number; height: number };
  /** From the edge of the box to the middle of its ring. */
  readonly out: number;
}

const stopIn = ({ frame }: Opened): Promise<Stop | null> =>
  frame.evaluate(() => {
    const one = document.activeElement;
    if (!(one instanceof HTMLElement) || one === document.body) return null;
    const ringed = getComputedStyle(one).outlineStyle === "none" ? one.closest(".search") : one;
    if (!ringed) return null;
    const { outlineOffset, outlineWidth } = getComputedStyle(ringed);
    const { x, y, width, height } = ringed.getBoundingClientRect();
    const name = `${one.tagName} ${one.className} ${one.ariaLabel ?? one.textContent}`.trim();
    const out = Number.parseFloat(outlineOffset) + Number.parseFloat(outlineWidth) / 2;
    return { name, box: { x, y, width, height }, out };
  });

const seen = async ({ frame }: Opened, on: boolean): Promise<string> => {
  await frame.evaluate((isOn) => {
    const plain = document.querySelector("#plain") ?? document.createElement("style");
    plain.id = "plain";
    plain.textContent = `* { outline-color: ${isOn ? "red" : "transparent"} !important }`;
    document.head.append(plain);
  }, on);
  return (await frame.page().screenshot({ animations: "disabled" })).toString("base64");
};

/** How much of each side of the ring is there to be seen, by its middle: the corners are round. */
const sidesOf = (eye: Page, pictures: string[], { box, out }: Stop) =>
  eye.evaluate(
    async ([both, { x, y, width, height }, away]) => {
      const [ringed, plain] = await Promise.all(
        both.map(async (one) => {
          const image = new Image();
          image.src = `data:image/png;base64,${one}`;
          await image.decode();
          const paper = new OffscreenCanvas(image.width, image.height).getContext("2d");
          if (!paper) throw new Error("no canvas");
          paper.drawImage(image, 0, 0);
          return paper.getImageData(0, 0, image.width, image.height);
        }),
      );
      const isInk = (atX: number, atY: number) => {
        const [left, top] = [Math.floor(atX), Math.floor(atY)];
        if (!ringed || !plain || left < 0 || top < 0) return false;
        if (left >= ringed.width || top >= ringed.height) return false;
        const from = (top * ringed.width + left) * 4;
        return [0, 1, 2].some(
          (at) => Math.abs((ringed.data[from + at] ?? 0) - (plain.data[from + at] ?? 0)) > 24,
        );
      };
      // A ring falls between two pixels where the box does.
      const differs = (atX: number, atY: number) =>
        [-1, 0, 1].some((near) => isInk(atX + near, atY) || isInk(atX, atY + near));
      const share = (at: (along: number) => readonly [number, number]) => {
        const steps = Array.from({ length: 21 }, (_, step) => 0.4 + (step / 20) * 0.2);
        return steps.filter((along) => differs(...at(along))).length / steps.length;
      };
      return [
        share((along) => [x + width * along, y - away]),
        share((along) => [x + width + away, y + height * along]),
        share((along) => [x + width * along, y + height + away]),
        share((along) => [x - away, y + height * along]),
      ];
    },
    [pictures, box, out] as const,
  );

async function walked(view: Opened): Promise<{ stops: string[]; cut: string[] }> {
  const page = view.frame.page();
  const eye = await page.context().browser()?.newPage();
  assert.ok(eye);
  const [stops, cut]: [string[], string[]] = [[], []];
  const frameAt = await (await view.frame.frameElement()).boundingBox();
  assert.ok(frameAt);
  // The network comes first, and only the keyboard has a ring shown.
  await view.finder.focus();
  await page.keyboard.press("Shift+Tab");
  for (let at = 0; at < 80; at += 1) {
    const stop = await stopIn(view);
    if (!stop) break;
    if (at > 0 && stop.name === stops[0]) break;
    stops.push(stop.name);
    const pictures = [await seen(view, true), await seen(view, false)];
    const box = { ...stop.box, x: stop.box.x + frameAt.x, y: stop.box.y + frameAt.y };
    const sides = await sidesOf(eye, pictures, { ...stop, box });
    const missing = SIDES.filter((_, side) => (sides[side] ?? 0) < 0.8);
    if (missing.length > 0) cut.push(`${stop.name}: ${missing.join(", ")}`);
    await seen(view, true);
    await page.keyboard.press("Tab");
  }
  await eye.close();
  return { stops, cut };
}

const passes = (stops: string[], names: readonly string[]) => {
  for (const one of names)
    assert.ok(
      stops.some((stop) => stop.includes(one)),
      `Tab goes by ${one}: ${stops.join(" | ")}`,
    );
};

test("whoever goes by Tab sees where they are, whole, in the network, its card and its legend", async (t) => {
  const view = await opened(t, { left: { ...STILL, "tisty.brainstyLegend": "open" } });
  await settled(view);
  await view.find("Notes");
  const { stops, cut } = await walked(view);
  passes(stops, ["FIGURE network", words.brainstyLegend, words.brainstyTurning]);
  passes(stops, [words.brainstyClosePreview, "Buy bread", words.copyLink]);
  assert.deepEqual(cut, []);

  await view.find("Buy bread");
  const next = await walked(view);
  passes(next.stops, ["Buy milk", words.copyLink]);
  assert.deepEqual(next.cut, []);
});

test("whoever goes by Tab sees where they are, whole, among the filters", async (t) => {
  const view = await opened(t, { left: STILL });
  await settled(view);
  await view.press(words.brainstyFilters);
  await view.press(words.brainstyStanding_done);
  const { stops, cut } = await walked(view);
  passes(stops, [words.brainstyKind_doc, words.brainstyAnyTag, words.brainstyEverything]);
  assert.deepEqual(cut, []);
});

test("what the search finds is seen whole as Tab goes by it", async (t) => {
  const view = await opened(t, { left: STILL });
  await settled(view);
  await view.finder.fill("Buy");
  const { stops, cut } = await walked(view);
  passes(stops, ["Buy bread", "Buy milk"]);
  assert.deepEqual(cut, []);
});
