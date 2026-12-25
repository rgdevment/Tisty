import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginAgentsWrite: vi.fn(),
  pluginAgentsHook: vi.fn(),
  pluginAgentsForm: vi.fn(),
  callToken: () => "token",
}));
const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke }));

import { pluginAgentsForm, pluginCall } from "../api/plugins";
import { fill, t } from "../locales";
import { writesAgents, writesHooks } from "../plugins/agentsProposing";
import { handOf } from "../plugins/gesture";
import { forgetNoes } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const saves = vi.mocked(pluginAgentsForm);
const plugin = { id: "acme", name: "Acme", granted: [], hears: [] } as unknown as OpenPlugin;
const hand = () => handOf(() => true);

const FOUND = {
  key: "key-1",
  name: "guard.sh",
  path: "/home/me/guard.sh",
  command: "sh guard.sh",
  agents: ["claude-code"],
  files: ["/home/me/.claude/settings.json"],
  event: "stop",
  tools: "any",
  timeout: 20,
  unfit: null,
  matcher: null,
  fits: [],
  thirdParty: false,
  speaks: false,
  beside: false,
};

const field = (word: Parameters<typeof t>[0]) => screen.getByLabelText<HTMLInputElement>(t(word));
const button = (word: Parameters<typeof t>[0]) =>
  screen.getByRole<HTMLButtonElement>("button", { name: t(word) });
const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function open(makes: "skill" | "hook", told: object) {
  render(<PluginAsking />);
  call.mockResolvedValue({ kind: "form", ticket: "ticket-1", makes, told });
  const method =
    makes === "skill"
      ? writesAgents(plugin, hand())["agents.createSkill"]
      : writesHooks(plugin, hand())["agents.createHook"];
  const answered = { promise: method.run(told, undefined) };
  await screen.findByText(fill("pluginFormBy", "Acme"));
  return answered;
}

beforeEach(() => {
  for (const one of [call, saves, tauri.invoke]) one.mockReset();
  saves.mockResolvedValue({ id: "doc-1", title: "Made", told: true });
  tauri.invoke.mockImplementation(async (command: string) =>
    command === "agent_hooks_found" ? [FOUND] : [],
  );
  forgetNoes();
});

afterEach(async () => {
  if (screen.queryByRole("dialog")) {
    await settle();
    await userEvent.keyboard("{Escape}");
  }
  cleanup();
});

describe("a plugin asks to make a skill or a hook without telling all of it", () => {
  it("opens the form of a skill with what it told, and saving it is the yes", async () => {
    const { promise } = await open("skill", { name: "pdf", to: "claude", everyone: false });
    expect(field("skillName").value).toBe("pdf");
    expect(screen.getByText(t("skillNewHere"))).toBeTruthy();
    expect(button("skillMake").disabled).toBe(true);
    await userEvent.type(field("skillAbout"), "Reads PDF files.");
    await settle();
    await userEvent.click(button("skillMake"));

    await expect(promise).resolves.toStrictEqual({ answer: "done", id: "doc-1" });
    expect(saves).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", {
      kind: "skill",
      name: "pdf",
      about: "Reads PDF files.",
      level: "claude",
      here: true,
    });
    expect(tauri.invoke).not.toHaveBeenCalledWith("agents_skill_new", expect.anything());
  });

  it("opens a skill of the shared folder on that choice, and saves it there", async () => {
    await open("skill", { name: "pdf", about: "Reads PDF files.", to: "shared" });
    await settle();
    await userEvent.click(button("skillMake"));

    expect(saves).toHaveBeenCalledExactlyOnceWith(
      "acme",
      "ticket-1",
      expect.objectContaining({ level: "codex" }),
    );
  });

  it("shows whole the description a plugin told, however long", async () => {
    const about = `Reads PDF files. ${"And then does more. ".repeat(40)}The end.`;
    await open("skill", { name: "pdf", about });
    expect(document.querySelector("[data-about]")?.textContent).toBe(about);
  });

  it("is not closed while what it saves is being made", async () => {
    let made: (doc: { id: string; title: string; told: boolean }) => void = () => undefined;
    saves.mockReturnValue(
      new Promise((done) => {
        made = done;
      }),
    );
    const { promise } = await open("skill", { name: "pdf", about: "Reads PDF files." });
    await settle();
    await userEvent.click(button("skillMake"));
    await userEvent.keyboard("{Escape}");
    await userEvent.click(button("cancel"));
    expect(screen.getByRole("dialog")).toBeTruthy();
    made({ id: "doc-1", title: "Made", told: true });
    await expect(promise).resolves.toStrictEqual({ answer: "done", id: "doc-1" });
  });

  it("takes no click before the person could see a form that came almost full", async () => {
    await open("skill", { name: "pdf", about: "Reads PDF files." });
    expect(button("skillMake").disabled).toBe(true);
    await settle();
    expect(button("skillMake").disabled).toBe(false);
  });

  it("makes the hook as the person left it, and keeps its id from who may not read it", async () => {
    saves.mockResolvedValue({ id: "doc-1", title: "Made", told: false });
    const { promise } = await open("hook", {
      kind: "new",
      name: "guard.py",
      event: "stop",
      timeoutSeconds: 30,
      agents: ["codex"],
      everyone: true,
    });
    await screen.findByLabelText(t("agentHookName"));
    expect(field("agentHookName").value).toBe("guard");
    await userEvent.type(field("agentHookName"), "-2");
    await settle();
    await userEvent.click(button("agentHookMake"));

    await expect(promise).resolves.toStrictEqual({ answer: "done", id: null });
    expect(saves).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", {
      kind: "hook",
      asked: {
        name: "guard-2.py",
        event: "stop",
        tools: "any",
        timeout: 30,
        agents: ["codex"],
        everyone: true,
      },
    });
  });

  it("lets the person bring one of their own from the same form", async () => {
    const { promise } = await open("hook", { kind: "new" });
    await userEvent.click(await screen.findByRole("button", { name: t("agentHookBring") }));
    await userEvent.click(await screen.findByRole("button", { name: t("agentHookBringIt") }));
    await expect(promise).resolves.toStrictEqual({ answer: "done", id: "doc-1" });
    expect(saves).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", {
      kind: "found",
      key: "key-1",
    });
    expect(tauri.invoke).not.toHaveBeenCalledWith("agent_hook_bring", expect.anything());
  });

  it("stays open with its reason when it could not be made, and closing it answers failed", async () => {
    saves.mockRejectedValue({ code: "agentSkillTaken", name: "pdf" });
    const { promise } = await open("skill", { name: "pdf", about: "Reads PDF files." });
    await settle();
    await userEvent.click(button("skillMake"));
    await vi.waitFor(() => expect(saves).toHaveBeenCalled());
    expect(await screen.findByText(fill("agentSkillTaken", "pdf"))).toBeTruthy();
    await userEvent.click(button("cancel"));
    await expect(promise).resolves.toStrictEqual({ answer: "failed", id: null });
  });
});
