import { existsSync, readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { inTheRepo, windowFiles } from "./repo";

const SYSTEM_READ = /\buserAgent(Data)?\b|navigator\s*\.\s*platform\b/;

// The system by name: whoever needs something of it asks `platform` for that capability.
const SYSTEM_NAMED = /\bon(Mac|Windows)\b|\bplatform\s*\.\s*name\b/;

const matching = (files: string[], asked: RegExp) =>
  files.filter((one) => asked.test(readFileSync(one, "utf8")));

const readers = (files: string[]) => matching(files, SYSTEM_READ);

const packageFiles = () =>
  readdirSync(inTheRepo("packages"))
    .map((one) => inTheRepo("packages", one, "src"))
    .filter((source) => existsSync(source))
    .flatMap((source) => windowFiles(source));

describe("which system the window runs on", () => {
  it("is read in one place, the packages' own, so the window and every package agree", () => {
    expect(readers([...windowFiles(), ...packageFiles()])).toEqual([
      inTheRepo("packages", "tisty-platform", "src", "current.ts"),
    ]);
  });

  it("is named only inside the platform package, so everything else asks for what it needs", () => {
    const own = inTheRepo("packages", "tisty-platform", "src");
    const outside = [...windowFiles(), ...packageFiles()].filter((one) => !one.startsWith(own));
    expect(matching(outside, SYSTEM_NAMED)).toEqual([]);
  });

  it("would catch a file that names the system", () => {
    for (const named of ["onMac && x", "if (onWindows)", 'platform.name === "linux"'])
      expect(SYSTEM_NAMED.test(named)).toBe(true);
    expect(SYSTEM_NAMED.test("platform.keys.command")).toBe(false);
  });

  it("reaches the window as the very keys the packages answer", async () => {
    const app = await import("../ui/macKeys");
    const shared = await import("tisty-diagrams/macKeys");
    expect(app.modKey).toBe(shared.modKey);
    expect(app.letterOf).toBe(shared.letterOf);
    expect(app.shortcut).toBe(shared.shortcut);
  });
});
