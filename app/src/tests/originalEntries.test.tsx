import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import OriginalEntries from "../ui/OriginalEntries";
import { entryShown, type Original } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  originals: [] as unknown[],
  after: [] as unknown[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return Promise.resolve(cmd === "agent_hook_originals" ? ipc.originals : ipc.after);
  },
}));

const RAW = '{ "type": "command", "command": "bash ~/guard.sh" }';

const original = (over: Partial<Original> = {}): Original => ({
  agent: "claude-code",
  at: "/home/me/.claude/settings.json",
  raw: RAW,
  print: "print-1",
  script: "/home/me/guard.sh",
  state: "offer",
  codex: false,
  ...over,
});

const ran = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
  ipc.originals = [];
  ipc.after = [];
});

describe("the agents' own entries of a brought hook", () => {
  it("shows nothing while the hook only waits, or has no entries", async () => {
    ipc.originals = [original({ state: "waiting" })];
    const { container } = render(<OriginalEntries file="doc-1" writable />);
    await waitFor(() => expect(ran("agent_hook_originals")).toHaveLength(1));
    expect(container.textContent).toBe("");
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("offers to take an entry out with the twice warning and a button", async () => {
    ipc.originals = [original()];
    render(<OriginalEntries file="doc-1" writable />);
    await screen.findByText(/so it runs twice: once through Tisty and once on its own/);
    expect(screen.getByRole("button", { name: "Take out Claude Code's entry" })).toBeTruthy();
    expect(ran("agent_hook_originals")[0].args).toEqual({ file: "doc-1" });
  });

  it("does not offer the button when the agent file cannot be written here", async () => {
    ipc.originals = [original()];
    render(<OriginalEntries file="doc-1" writable={false} />);
    await screen.findByText(/so it runs twice/);
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("asks first with the exact piece, and says nothing of Codex for other agents", async () => {
    ipc.originals = [original()];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: "Take out Claude Code's entry" }));
    await screen.findByText("Tisty will take only this out of /home/me/.claude/settings.json:");
    expect(screen.getByText(RAW)).toBeTruthy();
    expect(screen.queryByText(/approve your hooks again in \/hooks/)).toBeNull();
    expect(ran("agent_hook_take_original")).toHaveLength(0);
  });

  it("adds the Codex line only for Codex", async () => {
    ipc.originals = [original({ agent: "codex", codex: true })];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: /^Take out .*entry$/ }));
    await screen.findByText(/approve your hooks again in \/hooks/);
  });

  it("takes the entry out with the print it showed only on the yes", async () => {
    ipc.originals = [original()];
    ipc.after = [original({ state: "taken" })];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: "Take out Claude Code's entry" }));
    fireEvent.click(await screen.findByRole("button", { name: "Yes, take it out" }));
    await screen.findByText(/Tisty took Claude Code's own entry out of/);
    expect(ran("agent_hook_take_original")).toEqual([
      {
        cmd: "agent_hook_take_original",
        args: { file: "doc-1", agent: "claude-code", print: "print-1" },
      },
    ]);
    expect(
      screen.queryByText("Tisty will take only this out of /home/me/.claude/settings.json:"),
    ).toBeNull();
  });

  it("a no leaves everything as it was", async () => {
    ipc.originals = [original()];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: "Take out Claude Code's entry" }));
    fireEvent.click(await screen.findByRole("button", { name: "Not now" }));
    await waitFor(() =>
      expect(
        screen.queryByText("Tisty will take only this out of /home/me/.claude/settings.json:"),
      ).toBeNull(),
    );
    expect(ran("agent_hook_take_original")).toHaveLength(0);
  });

  it("tells why a script that answers the agent is left alone, with no button", async () => {
    ipc.originals = [original({ state: "speaks" })];
    render(<OriginalEntries file="doc-1" writable />);
    await screen.findByText(/the script answers the agent with text/);
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("shows a taken entry with a way back, and a refusal in plain words", async () => {
    ipc.originals = [original({ state: "taken" })];
    ipc.after = [original({ state: "offer" })];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: "Put it back" }));
    await waitFor(() => expect(ran("agent_hook_put_back")).toHaveLength(1));
    expect(ran("agent_hook_put_back")[0].args).toEqual({
      file: "doc-1",
      agent: "claude-code",
      at: "/home/me/.claude/settings.json",
      again: true,
    });
  });

  it("asks whether to put back an entry whose hook left, and answers yes or no", async () => {
    ipc.originals = [original({ state: "putBack" })];
    ipc.after = [original({ state: "waiting" })];
    const { unmount } = render(<OriginalEntries file="doc-1" writable />);
    await screen.findByText(/Tisty had taken the entry that ran this script out of/);
    expect(screen.getByText(RAW)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Yes, put it back" }));
    await waitFor(() => expect(ran("agent_hook_put_back")).toHaveLength(1));
    expect(ran("agent_hook_put_back")[0].args).toEqual({
      file: "doc-1",
      agent: "claude-code",
      at: "/home/me/.claude/settings.json",
      again: true,
    });
    unmount();

    ipc.calls.length = 0;
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(
      await screen.findByRole("button", { name: "No, leave it without this script" }),
    );
    await waitFor(() => expect(ran("agent_hook_put_back")).toHaveLength(1));
    expect(ran("agent_hook_put_back")[0].args.again).toBe(false);
  });
});

describe("the entry as the person reads it", () => {
  it("drops the indent the other lines share and the first line's start", () => {
    expect(entryShown('  {\n      "type": "command",\n      "command": "x"\n    }')).toBe(
      '{\n  "type": "command",\n  "command": "x"\n}',
    );
  });

  it("works for tabs and keeps a deeper indent relative to the shallowest", () => {
    expect(entryShown('\t{\n\t\t"a": 1,\n\t\t\t"b": 2\n\t}')).toBe('{\n\t"a": 1,\n\t\t"b": 2\n}');
  });

  it("reads CRLF lines and writes them back with LF", () => {
    expect(entryShown('{\r\n    "a": 1\r\n  }')).toBe('{\n  "a": 1\n}');
  });

  it("leaves a single line as it is, trimmed at its start", () => {
    expect(entryShown('   { "a": 1 }')).toBe('{ "a": 1 }');
    expect(entryShown("")).toBe("");
  });

  it("ignores blank lines for the shared indent and empties them", () => {
    expect(entryShown('{\n    "a": 1,\n   \n\n    "b": 2\n  }')).toBe(
      '{\n  "a": 1,\n\n\n  "b": 2\n}',
    );
  });

  it("shows the dedented text in the dialog that asks before taking an entry out", async () => {
    ipc.originals = [original({ raw: '{\n      "command": "bash ~/guard.sh"\n    }' })];
    render(<OriginalEntries file="doc-1" writable />);
    fireEvent.click(await screen.findByRole("button", { name: "Take out Claude Code's entry" }));
    await screen.findByText("Tisty will take only this out of /home/me/.claude/settings.json:");

    expect(document.querySelector("pre")?.textContent).toBe('{\n  "command": "bash ~/guard.sh"\n}');
  });
});
