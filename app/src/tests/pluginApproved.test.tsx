import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Kept, Row } from "../api/pluginKeeping";
import type { LinkedApproval } from "../api/plugins";
import { adopt, fill, t } from "../locales";
import PluginWindow from "../plugins/PluginWindow";
import { asksSure } from "../sure";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  kept: null as unknown,
  approved: [] as unknown[],
  refuse: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugin_kept") return Promise.resolve(structuredClone(ipc.kept));
    if (cmd === "plugin_places") return Promise.resolve({ lists: [], folders: [] });
    if (cmd === "plugin_linked_approved") return Promise.resolve(ipc.approved);
    if (cmd === "plugin_linked_withdraw") {
      if (ipc.refuse) return Promise.reject(new Error("no way back"));
      ipc.approved = (ipc.approved as LinkedApproval[]).filter(
        (one) => one.pattern !== args?.pattern,
      );
    }
    if (cmd === "plugin_folders_kept") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    onCloseRequested: () => Promise.resolve(() => {}),
  }),
}));

const SKILLS = "{home}/.claude/skills/**";
const ONE = "{home}/.claude/skills/one/SKILL.md";
const NOTES = "{home}/.claude/CLAUDE.md";

const place = (
  pattern: string,
  at: string | null,
  inside: readonly string[] = [],
): LinkedApproval => ({ pattern, at, inside });

const row = (): Row => ({
  id: "acme.tidy",
  name: "Tidy Helper",
  version: "1.2.0",
  provenance: "loose",
  official: false,
  standing: "ready",
  why: null,
  about: null,
  repository: null,
  failed: false,
  stopped: false,
  granted: [],
  off: [],
});

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async () => {
  ipc.kept = { row: row(), paused: null, package: null } satisfies Kept;
  render(<PluginWindow id="acme.tidy" />);
  await waitFor(() => expect(called("plugin_linked_approved").length).toBeGreaterThan(0));
};

const items = () => Array.from(document.querySelectorAll<HTMLElement>("[data-approved] > li"));

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.approved = [];
  ipc.refuse = false;
  asksSure(() => Promise.resolve(true));
});

afterEach(() => {
  asksSure(null);
  adopt("en");
});

describe("a plugin's own window, what the person allowed outside Tisty", () => {
  it("shows nothing when nothing is approved", async () => {
    await mount();

    expect(screen.queryByText(t("pluginApproved"))).toBeNull();
    expect(items()).toHaveLength(0);
  });

  it("lists each approved place", async () => {
    ipc.approved = [
      place(SKILLS, "C:\\Users\\a\\.claude\\skills\\"),
      place(NOTES, "C:\\Users\\a\\CLAUDE.md"),
    ];
    await mount();

    await screen.findByText(t("pluginApproved"));
    expect(items().map((one) => one.querySelector("bdi")?.parentElement?.textContent)).toEqual([
      "C:\\Users\\a\\.claude\\skills\\",
      "C:\\Users\\a\\CLAUDE.md",
    ]);
    expect(called("plugin_linked_approved")[0]?.args).toEqual({ id: "acme.tidy" });
  });

  it("says a file is inside the approved folder that reaches it", async () => {
    ipc.approved = [
      place(SKILLS, "C:\\skills\\"),
      place(ONE, "C:\\skills\\one\\SKILL.md", [SKILLS]),
    ];
    await mount();

    await screen.findByText(t("pluginApproved"));
    const [folder, file] = items();
    expect(folder?.textContent).not.toContain(fill("pluginApprovedInside", "C:\\skills\\"));
    expect(file?.textContent).toContain(fill("pluginApprovedInside", "C:\\skills\\"));
  });

  it("says a place this computer does not have", async () => {
    ipc.approved = [place("{wsl}/.codex/skills/*", null)];
    await mount();

    await screen.findByText(t("pluginApprovedNowhere"));
    expect(items()[0]?.textContent).toContain("{wsl}/.codex/skills/*");
  });

  it("takes a place back, asks again and drops the row", async () => {
    ipc.approved = [place(NOTES, "C:\\CLAUDE.md"), place(SKILLS, "C:\\skills\\")];
    await mount();
    await screen.findByText(t("pluginApproved"));
    const before = called("plugin_linked_approved").length;

    await userEvent.click(
      screen.getByRole("button", { name: `${t("pluginApprovedTake")}: C:\\CLAUDE.md` }),
    );

    await waitFor(() => expect(items()).toHaveLength(1));
    expect(called("plugin_linked_withdraw")[0]?.args).toEqual({ id: "acme.tidy", pattern: NOTES });
    expect(called("plugin_linked_approved").length).toBeGreaterThan(before);
    expect(screen.getByText(fill("pluginApprovedTaken", "Tidy Helper"))).toBeTruthy();
    expect(items()[0]?.textContent).toContain("C:\\skills\\");
  });

  it("reports a refusal to take a place back and keeps the row", async () => {
    ipc.approved = [place(NOTES, "C:\\CLAUDE.md")];
    ipc.refuse = true;
    await mount();
    await screen.findByText(t("pluginApproved"));

    await userEvent.click(
      screen.getByRole("button", { name: `${t("pluginApprovedTake")}: C:\\CLAUDE.md` }),
    );

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(items()).toHaveLength(1);
  });
});
