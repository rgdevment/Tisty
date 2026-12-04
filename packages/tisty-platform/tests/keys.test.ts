import { describe, expect, it } from "vitest";
import type { Pressed } from "../src/contract";
import { ctrlKeys } from "../src/ctrl/keys";
import { macKeys } from "../src/macos/keys";

const pressed = (key: string, held: Partial<Pressed> = {}): Pressed => ({
  key,
  code: "",
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  isComposing: false,
  ...held,
});

describe("a Mac's keys", () => {
  it("label as a Mac does", () => {
    expect(macKeys.shiftedShortcut("P")).toBe("⇧⌘P");
    expect([macKeys.command, macKeys.option, macKeys.commandAria]).toEqual(["⌘", "⌥", "Meta"]);
    expect([macKeys.pastePlain, macKeys.moveKeys]).toEqual(["⌥ Shift V", "⌃⌥"]);
    expect(macKeys.moveShortcuts).toBe("Control+Alt+ArrowUp Control+Alt+ArrowDown");
  });

  it("move a row on Control and Option alone", () => {
    expect(macKeys.moveKey(pressed("ArrowUp", { ctrlKey: true, altKey: true }))).toBe(true);
    expect(macKeys.moveKey(pressed("ArrowUp", { altKey: true }))).toBe(false);
    expect(
      macKeys.moveKey(pressed("ArrowUp", { ctrlKey: true, altKey: true, metaKey: true })),
    ).toBe(false);
    expect(
      macKeys.moveKey(pressed("ArrowUp", { ctrlKey: true, altKey: true, shiftKey: true })),
    ).toBe(false);
  });

  it("ask for the menu on the right button or on Control and a click", () => {
    expect(macKeys.menuClick({ button: 2, ctrlKey: false })).toBe(true);
    expect(macKeys.menuClick({ button: 0, ctrlKey: true })).toBe(true);
    expect(macKeys.menuClick({ button: 0, ctrlKey: false })).toBe(false);
    expect(macKeys.menuClick({ button: 1, ctrlKey: true })).toBe(false);
    expect(macKeys.menuChoosesWord).toBe(true);
  });

  it("delete on Delete or ⌘ and Backspace", () => {
    expect(macKeys.deletes(pressed("Delete"))).toBe(true);
    expect(macKeys.deletes(pressed("Backspace", { metaKey: true }))).toBe(true);
    expect(macKeys.deletes(pressed("Backspace"))).toBe(false);
    expect(macKeys.hushedInFields).toEqual(["e"]);
  });

  it("walk the caret on Control and a letter alone", () => {
    expect(macKeys.caretWalk(pressed("a", { ctrlKey: true }), "a")).toBe("start");
    expect(macKeys.caretWalk(pressed("e", { ctrlKey: true }), "e")).toBe("end");
    expect(macKeys.caretWalk(pressed("x", { ctrlKey: true }), "x")).toBeNull();
    expect(macKeys.caretWalk(pressed("a", { ctrlKey: true, metaKey: true }), "a")).toBeNull();
    expect(macKeys.caretWalk(pressed("a", { ctrlKey: true, altKey: true }), "a")).toBeNull();
    expect(macKeys.caretWalk(pressed("a"), "a")).toBeNull();
  });

  it("send ⌘ and an arrow to the edge as seen", () => {
    expect(macKeys.commandEdge(pressed("ArrowLeft", { metaKey: true }))).toEqual({
      toStart: true,
      visual: true,
    });
    expect(macKeys.commandEdge(pressed("ArrowRight", { metaKey: true }))).toEqual({
      toStart: false,
      visual: true,
    });
    expect(macKeys.commandEdge(pressed("ArrowUp", { metaKey: true }))).toBeNull();
    expect(macKeys.commandEdge(pressed("ArrowLeft", { metaKey: true, ctrlKey: true }))).toBeNull();
    expect(macKeys.commandEdge(pressed("ArrowLeft", { metaKey: true, altKey: true }))).toBeNull();
    expect(macKeys.commandEdge(pressed("ArrowLeft"))).toBeNull();
  });

  it("give Home and End their line, alone", () => {
    expect(macKeys.lineKey(pressed("Home"))).toEqual({ toStart: true, reaching: false });
    expect(macKeys.lineKey(pressed("End", { shiftKey: true }))).toEqual({
      toStart: false,
      reaching: true,
    });
    expect(macKeys.lineKey(pressed("Home", { isComposing: true }))).toBeNull();
    for (const held of ["metaKey", "ctrlKey", "altKey"] as const)
      expect(macKeys.lineKey(pressed("Home", { [held]: true }))).toBeNull();
    expect(macKeys.lineKey(pressed("a"))).toBeNull();
  });

  it("reach the page's ends with arrows too, but not with Control", () => {
    expect(macKeys.pageEdge(pressed("ArrowUp"))).toBe("start");
    expect(macKeys.pageEdge(pressed("ArrowDown"))).toBe("end");
    expect(macKeys.pageEdge(pressed("End"))).toBe("end");
    expect(macKeys.pageEdge(pressed("ArrowUp", { ctrlKey: true }))).toBeNull();
    expect(macKeys.pageEdge(pressed("Home", { ctrlKey: true }))).toBe("start");
    expect(macKeys.pageEdge(pressed("x"))).toBeNull();
  });
});

describe("the keys where Ctrl commands", () => {
  it("label as Windows and Linux do", () => {
    expect(ctrlKeys.shiftedShortcut("P")).toBe("Ctrl+Shift+P");
    expect([ctrlKeys.command, ctrlKeys.option, ctrlKeys.commandAria]).toEqual([
      "Ctrl",
      "Alt",
      "Control",
    ]);
    expect([ctrlKeys.pastePlain, ctrlKeys.moveKeys]).toEqual(["Shift V", "Alt"]);
    expect(ctrlKeys.moveShortcuts).toBe("Alt+ArrowUp Alt+ArrowDown");
  });

  it("move a row on Alt, ask the menu on the right button, delete on Delete", () => {
    expect(ctrlKeys.moveKey(pressed("ArrowUp", { altKey: true }))).toBe(true);
    expect(ctrlKeys.moveKey(pressed("ArrowUp", { ctrlKey: true }))).toBe(false);
    expect(ctrlKeys.menuClick({ button: 2, ctrlKey: false })).toBe(true);
    expect(ctrlKeys.menuClick({ button: 0, ctrlKey: true })).toBe(false);
    expect(ctrlKeys.menuChoosesWord).toBe(false);
    expect(ctrlKeys.deletes(pressed("Delete"))).toBe(true);
    expect(ctrlKeys.deletes(pressed("Backspace", { metaKey: true }))).toBe(false);
    expect(ctrlKeys.hushedInFields).toEqual([]);
  });

  it("leave the caret, the line and the arrows to the system", () => {
    expect(ctrlKeys.caretWalk(pressed("a", { ctrlKey: true }), "a")).toBeNull();
    expect(ctrlKeys.commandEdge(pressed("ArrowLeft", { metaKey: true }))).toBeNull();
    expect(ctrlKeys.lineKey(pressed("Home"))).toBeNull();
    expect(ctrlKeys.pageEdge(pressed("Home"))).toBe("start");
    expect(ctrlKeys.pageEdge(pressed("End"))).toBe("end");
    expect(ctrlKeys.pageEdge(pressed("ArrowUp"))).toBeNull();
  });
});
