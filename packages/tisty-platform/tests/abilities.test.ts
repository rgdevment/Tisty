import { describe, expect, it } from "vitest";
import { linux } from "../src/linux";
import { macos } from "../src/macos";
import { windows } from "../src/windows";

describe("what each system says its own way", () => {
  it("hides to the menu bar on a Mac and to the tray elsewhere", () => {
    expect(macos.words).toEqual({ closingHide: "closingHideBar", noticeUrgent: "noticeUrgentMac" });
    for (const system of [windows, linux])
      expect(system.words).toEqual({
        closingHide: "closingHide",
        noticeUrgent: "noticeUrgentWindows",
      });
  });
});

describe("what each system can do", () => {
  it("is a Mac's: HEIC drawn, native typing, the Apple calendar, drops in CSS pixels", () => {
    expect(macos.abilities).toEqual({
      heicDrawn: true,
      pasteByKeys: false,
      nativeTyping: true,
      appleCalendar: true,
      hookExt: "sh",
      dropInCss: true,
      clickAsksFrame: 2,
      clickFocusesButton: false,
      startupSettings: null,
      schemeOrigin: expect.any(Function),
    });
  });

  it("is Windows': native typing, PowerShell hooks and its startup apps page", () => {
    expect(windows.abilities).toEqual({
      heicDrawn: false,
      pasteByKeys: false,
      nativeTyping: true,
      appleCalendar: false,
      hookExt: "ps1",
      dropInCss: false,
      clickAsksFrame: 1,
      clickFocusesButton: true,
      startupSettings: "ms-settings:startupapps",
      schemeOrigin: expect.any(Function),
    });
  });

  it("is today's neither Mac nor Windows on Linux: pasting by keys, shell hooks", () => {
    expect(linux.abilities).toEqual({
      ...windows.abilities,
      pasteByKeys: true,
      nativeTyping: false,
      hookExt: "sh",
      schemeOrigin: expect.any(Function),
    });
  });

  it("serves a scheme of its own as the scheme on a Mac, and behind http elsewhere", () => {
    expect(macos.abilities.schemeOrigin("demo")).toBe("demo://localhost");
    for (const system of [windows, linux])
      expect(system.abilities.schemeOrigin("demo")).toBe("http://demo.localhost");
  });

  it("names a place of its own on Windows alone", () => {
    expect(windows.abilities.schemeOrigin("demo", "abc")).toBe("http://demo.abc.addons.localhost");
    expect(linux.abilities.schemeOrigin("demo", "abc")).toBe("http://demo.localhost");
    expect(macos.abilities.schemeOrigin("demo", "abc")).toBe("demo://localhost");
  });
});
