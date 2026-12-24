import { describe, expect, it } from "vitest";
import { pictured } from "../src/core/files.ts";

describe("the files that show a picture", () => {
  it("are the ones the page draws and the HEIC that Tisty draws for it", () => {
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
    expect(shown).toEqual(["a.png", "a.JPG", "a.heic", "a.HEIC"]);
  });
});
