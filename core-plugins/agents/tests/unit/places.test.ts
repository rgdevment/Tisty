import assert from "node:assert/strict";
import { test } from "node:test";
import { fileSaid, placeSaid } from "../../src/ui/saying/places.ts";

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

test("a place is said as the person reads it", () => {
  for (const [told, said] of SAID) assert.equal(placeSaid(told), said);
});

test("a file is said with the slashes of the system", (t) => {
  const system = t.mock.getter(navigator, "userAgent", () => "Mozilla/5.0 (Windows NT 10.0)");
  assert.equal(fileSaid("{home}/.claude/CLAUDE.md"), "~\\.claude\\CLAUDE.md");
  assert.equal(fileSaid("{other}/1a2b3c4d/CLAUDE.md"), "…\\CLAUDE.md");
  system.mock.mockImplementation(() => "Mozilla/5.0 (X11; Linux x86_64)");
  assert.equal(fileSaid("{home}/.claude/CLAUDE.md"), "~/.claude/CLAUDE.md");
});
