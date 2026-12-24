import { afterEach, describe, expect, it, vi } from "vitest";
import { fileSaid, placeSaid } from "../src/places";

afterEach(() => vi.unstubAllGlobals());

const SAID = [
  ["{home}", "~"],
  ["{home}/.claude/CLAUDE.md", "~/.claude/CLAUDE.md"],
  ["{wsl}/.codex/hooks.json", "~/.codex/hooks.json"],
  ["{env:CLAUDE_CONFIG_DIR}/CLAUDE.md", "CLAUDE_CONFIG_DIR/CLAUDE.md"],
  ["{env:CODEX_HOME}", "CODEX_HOME"],
  ["{other}/1a2b3c4d/CLAUDE.md", "…/CLAUDE.md"],
  ["", ""],
  ["docs/a.md", "docs/a.md"],
] as const;

describe("a place as the person reads it", () => {
  it.each(SAID)("says %s as %s", (told, said) => {
    expect(placeSaid(told)).toBe(said);
  });

  it("writes a file with the slashes of Windows there", () => {
    vi.stubGlobal("navigator", { userAgent: "Mozilla/5.0 (Windows NT 10.0)" });

    expect(fileSaid("{home}/.claude/CLAUDE.md")).toBe("~\\.claude\\CLAUDE.md");
    expect(fileSaid("{other}/1a2b3c4d/CLAUDE.md")).toBe("…\\CLAUDE.md");
  });

  it("keeps the slashes anywhere else", () => {
    vi.stubGlobal("navigator", { userAgent: "Mozilla/5.0 (X11; Linux x86_64)" });

    expect(fileSaid("{home}/.claude/CLAUDE.md")).toBe("~/.claude/CLAUDE.md");
  });
});
