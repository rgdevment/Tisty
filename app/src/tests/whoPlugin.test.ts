import { afterEach, describe, expect, it } from "vitest";
import { setOpen } from "../plugins/host";
import { clientNamed, knowAgents } from "../who";

const kanban = {
  id: "kanban-board",
  name: "Kanban",
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: [],
};

afterEach(() => {
  setOpen(null);
  knowAgents(undefined);
});

describe("a plugin's write in the history", () => {
  it("is signed with the plugin's name, not the mark Tisty keeps it by", () => {
    setOpen([kanban]);
    expect(clientNamed("plugin:kanban-board")).toBe("Kanban");
  });

  it("falls back to its id when the plugin is no longer open", () => {
    expect(clientNamed("plugin:kanban-board")).toBe("kanban-board");
  });

  it("leaves a client's own name as it was", () => {
    knowAgents({}, { clients: { "claude-code": "Claude Code" } });
    expect(clientNamed("claude-code")).toBe("Claude Code");
    expect(clientNamed("codex")).toBe("codex");
  });
});
