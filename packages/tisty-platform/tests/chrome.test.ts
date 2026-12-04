import { describe, expect, it } from "vitest";
import { linux } from "../src/linux";
import { macos } from "../src/macos";
import { windows } from "../src/windows";

describe("the frame each system draws", () => {
  it("is a Mac's lights, that fade while away and grow on a double click", () => {
    expect(macos.chrome).toEqual({
      buttons: "lights",
      dimsWhenAway: true,
      doubleClickGrows: true,
      rail: 76,
      scrollArrows: false,
    });
  });

  it("is minimise, maximise and close on Windows, with arrows on the scrollbar", () => {
    expect(windows.chrome).toEqual({
      buttons: "caption",
      dimsWhenAway: false,
      doubleClickGrows: false,
      rail: 56,
      scrollArrows: true,
    });
  });

  it("is minimise, maximise and close on Linux, with a bare scrollbar", () => {
    expect(linux.chrome).toEqual({ ...windows.chrome, scrollArrows: false });
  });

  it.each([macos, windows, linux])("leaves room for the buttons on $name's rail", (system) => {
    expect(system.chrome.rail).toBeGreaterThanOrEqual(56);
  });
});
