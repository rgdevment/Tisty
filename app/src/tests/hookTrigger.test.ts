import { describe, expect, it } from "vitest";
import { triggerFits, triggerIn, withTrigger } from "../userHooks";

const HOOK =
  "---\nagent: global/hook/guard.ps1\ntitle: guard.ps1\nhook-event: before-tool\nhook-tools: shell\nhook-timeout: 10\nhook-agents: [claude-code, codex]\n---\n```ps1\nexit 0\n```\n";

describe("a hook's moment, read from and written to its lines", () => {
  it("reads every hook- line", () => {
    expect(triggerIn(HOOK)).toEqual({
      event: "before-tool",
      tools: "shell",
      timeout: 10,
      agents: ["claude-code", "codex"],
    });
  });

  it("rewrites only the hook- lines, in the order the core writes them", () => {
    const next = withTrigger(HOOK, {
      event: "after-tool",
      tools: "write",
      timeout: 45,
      agents: ["cursor"],
    });
    expect(next).toBe(
      "---\nagent: global/hook/guard.ps1\ntitle: guard.ps1\nhook-event: after-tool\nhook-tools: write\nhook-timeout: 45\nhook-agents: [cursor]\n---\n```ps1\nexit 0\n```\n",
    );
    expect(triggerIn(next)).toEqual({
      event: "after-tool",
      tools: "write",
      timeout: 45,
      agents: ["cursor"],
    });
  });

  it("writes any tool for a moment that is not around one", () => {
    const next = withTrigger(HOOK, { ...triggerIn(HOOK), event: "start" });
    expect(triggerIn(next).tools).toBe("any");
  });

  it("keeps a file written with CRLF in CRLF", () => {
    const crlf = HOOK.split("\n").join("\r\n");
    const next = withTrigger(crlf, { ...triggerIn(crlf), timeout: 20 });
    expect(next).toBe(crlf.replace("hook-timeout: 10", "hook-timeout: 20"));
  });

  it("fits only whole seconds in range and at least one agent the form shows", () => {
    const fine = triggerIn(HOOK);
    expect(triggerFits(fine)).toBe(true);
    expect(triggerFits({ ...fine, timeout: 1.5 })).toBe(false);
    expect(triggerFits({ ...fine, timeout: 601 })).toBe(false);
    expect(triggerFits({ ...fine, agents: ["someday-agent"] })).toBe(false);
  });
});
