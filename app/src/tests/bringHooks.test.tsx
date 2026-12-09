import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import BringHooks from "../ui/BringHooks";
import type { FoundHook } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  found: [] as unknown[],
  bring: (): Promise<unknown> => Promise.resolve({ id: "doc-1", title: "guard.sh" }),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return cmd === "agent_hooks_found" ? Promise.resolve(ipc.found) : ipc.bring();
  },
}));

const hook = (over: Partial<FoundHook> = {}): FoundHook => ({
  key: "k1",
  name: "guard.sh",
  command: "~/guard.sh",
  path: "/home/me/guard.sh",
  agents: ["claude-code"],
  files: ["/home/me/.claude/settings.json"],
  event: "before-tool",
  tools: "shell",
  timeout: 30,
  unfit: null,
  matcher: null,
  fits: [],
  thirdParty: false,
  speaks: false,
  beside: false,
  ...over,
});

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
  ipc.found = [];
  ipc.bring = () => Promise.resolve({ id: "doc-1", title: "guard.sh" });
});

describe("the list of hooks already in the agents", () => {
  it("says there are none for an empty list", async () => {
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByText("Your agents have no hooks of their own on this computer.");
    expect(screen.queryByRole("button", { name: "Bring it" })).toBeNull();
  });

  it("offers a fit hook with the twice warning and none of the others", async () => {
    ipc.found = [hook()];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByRole("button", { name: "Bring it" });
    expect(
      screen.getByText(/take that entry out of \/home\/me\/\.claude\/settings\.json/),
    ).toBeTruthy();
    expect(screen.queryByText(/someone else wrote it/)).toBeNull();
    expect(screen.queryByText(/answer the agent with what it prints/)).toBeNull();
    expect(screen.queryByText(/looks for files next to it/)).toBeNull();
  });

  it("shows third party, speaks and beside warnings when they apply", async () => {
    ipc.found = [hook({ thirdParty: true, speaks: true, beside: true })];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByRole("button", { name: "Bring it" });
    expect(screen.getByText(/someone else wrote it/)).toBeTruthy();
    expect(screen.getByText(/answer the agent with what it prints/)).toBeTruthy();
    expect(screen.getByText(/looks for files next to it/)).toBeTruthy();
    expect(screen.getByText(/take that entry out of/)).toBeTruthy();
  });

  it("shows the reason of one that does not fit, without a button or warnings", async () => {
    ipc.found = [
      hook({ key: "k2", unfit: "secret", event: null, tools: null, name: "", thirdParty: true }),
    ];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByText(/holds a credential/);
    expect(screen.queryByRole("button", { name: "Bring it" })).toBeNull();
    expect(screen.queryByText(/someone else wrote it/)).toBeNull();
    expect(screen.queryByText(/take that entry out of/)).toBeNull();
  });

  it("names the narrower matcher and the one Tisty writes", async () => {
    ipc.found = [
      hook({
        unfit: "narrower",
        event: null,
        tools: null,
        matcher: "Bash",
        fits: ["^(Bash|PowerShell)$"],
      }),
    ];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByText(
      /«Bash» covers fewer tools than the one Tisty writes, «\^\(Bash\|PowerShell\)\$»/,
    );
    expect(screen.queryByRole("button", { name: "Bring it" })).toBeNull();
  });

  it("lists the matchers that would fit one Tisty does not write", async () => {
    ipc.found = [
      hook({
        unfit: "matcher",
        event: null,
        tools: null,
        matcher: "^Read$",
        fits: ["^Bash$", "^Edit$"],
      }),
    ];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByText(/does not write the matcher «\^Read\$» at this moment/);
    expect(screen.getByText(/\^Bash\$ · \^Edit\$/)).toBeTruthy();
  });

  it("says to leave the matcher empty when Tisty writes none at that moment", async () => {
    ipc.found = [hook({ unfit: "matcher", event: null, tools: null, matcher: "x", fits: [] })];
    render(<BringHooks onMade={vi.fn()} onClose={vi.fn()} />);
    await screen.findByText(
      /writes no matcher at this moment, and this one says «x»\. To bring it, leave it empty/,
    );
  });

  it("brings one by its key and hands the made hook on", async () => {
    ipc.found = [hook({ key: "a" }), hook({ key: "b", path: "/home/me/other.sh" })];
    const onMade = vi.fn();
    render(<BringHooks onMade={onMade} onClose={vi.fn()} />);
    const buttons = await screen.findAllByRole("button", { name: "Bring it" });
    fireEvent.click(buttons[1]);
    await waitFor(() => expect(onMade).toHaveBeenCalledWith({ id: "doc-1", title: "guard.sh" }));
    expect(ipc.calls[ipc.calls.length - 1]).toEqual({
      cmd: "agent_hook_bring",
      args: { key: "b" },
    });
  });

  it("says what was refused and does not hand anything on", async () => {
    ipc.found = [hook()];
    ipc.bring = () => Promise.reject({ code: "agentHookNameTaken" });
    const onMade = vi.fn();
    render(<BringHooks onMade={onMade} onClose={vi.fn()} />);
    fireEvent.click(await screen.findByRole("button", { name: "Bring it" }));
    await screen.findByText("A hook already has that name");
    expect(onMade).not.toHaveBeenCalled();
  });

  it("closes with Not now", async () => {
    const onClose = vi.fn();
    render(<BringHooks onMade={vi.fn()} onClose={onClose} />);
    await screen.findByText(/no hooks of their own/);
    fireEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(onClose).toHaveBeenCalled();
  });
});
