import assert from "node:assert/strict";
import { test } from "node:test";
import { pictured } from "../../src/core/files.ts";

test("the files that show a picture are the ones the page draws and the HEIC that Tisty draws for it", () => {
  const shown = [
    "a.png",
    "a.JPG",
    "a.heic",
    "a.HEIC",
    "a.svg",
    "a.avif",
    "a.pdf",
    "a.mp4",
    "a",
  ].filter((one) => pictured(`attachments/${one}`));
  assert.deepEqual(shown, ["a.png", "a.JPG", "a.heic", "a.HEIC", "a.svg", "a.avif"]);
});
