import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed, Row } from "../api/pluginKeeping";
import type { LinkedApproval } from "../api/plugins";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { asksSure } from "../sure";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  listed: null as unknown,
  approved: [] as unknown[],
  refuse: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed") return Promise.resolve(structuredClone(ipc.listed));
    if (cmd === "plugin_places") return Promise.resolve({ lists: [], folders: [] });
    if (cmd === "plugin_linked_approved") return Promise.resolve(ipc.approved);
    if (cmd === "plugin_linked_withdraw") {
      if (ipc.refuse) return Promise.reject(new Error("no way back"));
      ipc.approved = (ipc.approved as LinkedApproval[]).filter(
        (one) => one.pattern !== args?.pattern,
      );
    }
    if (cmd === "plugins_away" || cmd === "plugins_community") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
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
  failed: false,
  stopped: false,
  granted: [],
  off: [],
});

const listing = (): Listed => ({ community: true, safe: null, plugins: [row()] });

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async () => {
  ipc.listed = listing();
  const tell = vi.fn();
  const fail = vi.fn();
  render(<Plugins tell={tell} fail={fail} />);
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugin_linked_approved").length).toBeGreaterThan(0));
  return { tell, fail };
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
  setOpen(null);
  adopt("en");
});

describe("Settings > Plugins, what the person allowed outside Tisty", () => {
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
    const { tell } = await mount();
    await screen.findByText(t("pluginApproved"));
    const before = called("plugin_linked_approved").length;

    await userEvent.click(
      screen.getByRole("button", { name: `${t("pluginApprovedTake")}: C:\\CLAUDE.md` }),
    );

    await waitFor(() => expect(items()).toHaveLength(1));
    expect(called("plugin_linked_withdraw")[0]?.args).toEqual({ id: "acme.tidy", pattern: NOTES });
    expect(called("plugin_linked_approved").length).toBeGreaterThan(before);
    expect(tell).toHaveBeenCalledWith({
      card: "plugins",
      text: fill("pluginApprovedTaken", "Tidy Helper"),
    });
    expect(items()[0]?.textContent).toContain("C:\\skills\\");
  });

  it("reports a refusal to take a place back and keeps the row", async () => {
    ipc.approved = [place(NOTES, "C:\\CLAUDE.md")];
    ipc.refuse = true;
    const { fail } = await mount();
    await screen.findByText(t("pluginApproved"));

    await userEvent.click(
      screen.getByRole("button", { name: `${t("pluginApprovedTake")}: C:\\CLAUDE.md` }),
    );

    await waitFor(() => expect(fail).toHaveBeenCalled());
    expect(fail.mock.calls[0]?.[0]).toMatchObject({ card: "plugins" });
    expect(items()).toHaveLength(1);
  });
});
