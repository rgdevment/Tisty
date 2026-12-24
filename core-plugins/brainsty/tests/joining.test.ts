import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";

const APP = resolve(__dirname, "../../../app/src");
const OURS = resolve(__dirname, "../src");
const read = (at: string) => readFileSync(at, "utf8").replaceAll("\r\n", "\n");

it("waits with the drawing Tisty shows over it, so letting go of the view changes nothing", () => {
  const drawing = "ui/Joining.tsx";
  expect(read(resolve(OURS, drawing))).toBe(read(resolve(APP, drawing)));
});
