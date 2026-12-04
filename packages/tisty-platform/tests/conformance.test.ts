import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import type { Platform } from "../src/contract";
import { linux } from "../src/linux";
import { macos } from "../src/macos";
import { windows } from "../src/windows";

const SOURCE = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const SYSTEMS: Record<string, Platform> = { macos, windows, linux };
// Folders that lend code to systems without being one.
const LENDERS = ["ctrl"];

const held = (ctrlKey: boolean, metaKey: boolean) => ({ ctrlKey, metaKey });

describe("every system fulfils the whole Platform", () => {
  it("has one folder per system, and only those besides the lenders", () => {
    const folders = readdirSync(SOURCE, { withFileTypes: true })
      .filter((one) => one.isDirectory())
      .map((one) => one.name)
      .sort();
    expect(folders).toEqual([...Object.keys(SYSTEMS), ...LENDERS].sort());
  });

  it.each(Object.entries(SYSTEMS))("%s says its own name", (folder, system) => {
    expect(system.name).toBe(folder);
  });

  it.each(Object.entries(SYSTEMS))(
    "%s writes every shortcut with its key and a mark",
    (_, system) => {
      const written = system.keys.shortcut("K");
      expect(written.endsWith("K")).toBe(true);
      expect(written.length).toBeGreaterThan(1);
    },
  );

  it.each(Object.entries(SYSTEMS))(
    "%s commands with one held key and not with none",
    (_, system) => {
      expect(system.keys.modKey(held(false, false))).toBe(false);
      expect(system.keys.modKey(held(true, false)) || system.keys.modKey(held(false, true))).toBe(
        true,
      );
    },
  );
});

const LABELS = [
  "command",
  "option",
  "commandAria",
  "pastePlain",
  "moveKeys",
  "moveShortcuts",
] as const;

describe("every system labels its keys", () => {
  it.each(Object.entries(SYSTEMS))("%s gives every label some words", (_, system) => {
    for (const label of LABELS) expect(system.keys[label].trim(), label).not.toBe("");
    expect(system.keys.shiftedShortcut("P").endsWith("P")).toBe(true);
  });
});

describe("the keys of each system", () => {
  it("command with ⌘ alone on a Mac", () => {
    expect(macos.keys.modKey(held(false, true))).toBe(true);
    expect(macos.keys.modKey(held(true, false))).toBe(false);
    expect(macos.keys.shortcut("K")).toBe("⌘K");
  });

  it.each([windows, linux])("command with Ctrl, or ⌘ from a Mac keyboard, on $name", (system) => {
    expect(system.keys.modKey(held(true, false))).toBe(true);
    expect(system.keys.modKey(held(false, true))).toBe(true);
    expect(system.keys.shortcut("K")).toBe("Ctrl+K");
  });
});
