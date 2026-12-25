import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginAgentsWrite: vi.fn(),
  pluginAgentsHook: vi.fn(),
  callToken: () => "token",
}));

import { pluginAgentsHook, pluginAgentsWrite, pluginCall } from "../api/plugins";
import { fill, t } from "../locales";
import { type AGENTS_HOOKS, writesHooks } from "../plugins/agentsProposing";
import { handOf } from "../plugins/gesture";
import { forgetNoes } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginAgentsHook);

type Method = (typeof AGENTS_HOOKS)[number];

const looked = (over: Record<string, unknown> = {}) => ({
  kind: "hook",
  ticket: "ticket-1",
  print: "print-1",
  does: "registers",
  name: "guard.sh",
  script: "#!/bin/sh\nexit 2\n",
  event: "before-tool",
  tools: "shell",
  seconds: 20,
  agents: ["Claude Code"],
  source: null,
  distro: null,
  came: null,
  needs: null,
  warns: [],
  everywhere: false,
  door: true,
  files: [
    { agent: "Claude Code", at: "/home/me/.claude/settings.json", does: "writes", raw: null },
  ],
  idle: [],
  ...over,
});

const plugin = {
  id: "acme",
  name: "Acme",
  provenance: "reviewed",
  granted: ["agents.hooks"],
} as unknown as OpenPlugin;

const ask = (method: Method = "agents.setHook", allowed = () => true) =>
  writesHooks(
    plugin,
    handOf(() => allowed()),
  )[method].run({ id: "h", on: true }, undefined);

let reach: (() => void) | undefined;
class Watching {
  constructor(private readonly tell: (all: object[]) => void) {}
  observe() {
    reach = () => this.tell([{ isIntersecting: true, intersectionRatio: 1 }]);
  }
  disconnect() {}
}

const button = (word: Parameters<typeof t>[0]) =>
  screen.getByRole<HTMLButtonElement>("button", { name: t(word) });
const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

// The question is up and nobody answered it: its promise is left to the test.
async function up(over: Record<string, unknown> = {}, method?: Method) {
  render(<PluginAsking />);
  call.mockResolvedValue(looked(over));
  const answered = { promise: ask(method) };
  await screen.findByRole("dialog");
  await settle();
  return answered;
}

beforeEach(() => {
  vi.stubGlobal("IntersectionObserver", Watching);
  reach = undefined;
  call.mockReset();
  yes.mockReset();
  yes.mockResolvedValue({ id: null, left: [] });
  vi.mocked(pluginAgentsWrite).mockReset();
  forgetNoes();
});

afterEach(async () => {
  if (screen.queryByRole("dialog")) {
    await settle();
    await userEvent.keyboard("{Escape}");
  }
  cleanup();
  vi.unstubAllGlobals();
});

describe("a plugin asks to register a hook", () => {
  it("scrolls the script with the rest of the question, with no second bar inside to hide its end", async () => {
    await up();
    const script = screen.getByRole("region", { name: t("pluginRunScript") });
    expect(script.className).not.toContain("overflow");
    expect(script.closest(".overflow-auto")).not.toBeNull();
  });

  it("lets the yes be given only once the script was seen to its end", async () => {
    const { promise } = await up();
    expect(screen.getByText(/exit 2/)).toBeTruthy();
    expect(button("agentHookAskYes").disabled).toBe(true);
    await userEvent.click(button("agentHookAskYes"));
    expect(yes).not.toHaveBeenCalled();

    act(() => reach?.());
    await userEvent.click(button("agentHookAskYes"));

    await expect(promise).resolves.toStrictEqual({ answer: "done" });
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", true);
    expect(pluginAgentsWrite).not.toHaveBeenCalled();
  });

  it("names the file it writes, the agent that cannot take it and what comes back", async () => {
    await up({
      files: [
        { agent: "Claude Code", at: "/home/me/one.json", does: "writes", raw: null },
        { agent: "Codex", at: "/home/me/two.json", does: "leaves", raw: null },
        { agent: "Cursor", at: "/home/me/three.json", does: "returns", raw: "bash own.sh" },
      ],
      idle: [
        { agent: "Gemini CLI", why: "not-installed" },
        { agent: "Factory Droid", why: "would-override" },
      ],
    });
    const said = screen.getByRole("dialog").textContent ?? "";
    for (const words of [
      t("agentHookAskFiles"),
      t("pluginHookLeaves"),
      t("pluginHookReturns"),
      "one.json",
      "two.json",
      "three.json",
      "bash own.sh",
      `Gemini CLI · ${t("agentHookAgentNotInstalled")}`,
      `Factory Droid · ${t("agentHookAgentOverrides")}`,
    ])
      expect(said).toContain(words);
  });

  it("says what may go wrong before the yes", async () => {
    await up({ door: false, needs: "py", tools: "any", seconds: 2 });
    const said = screen.getByRole("dialog").textContent ?? "";
    expect(said).toContain(t("agentHookDoorShut"));
    expect(said).toContain(fill("agentHookNoInterpreter", "py"));
    expect(said).toContain(fill("agentHookShortOnEveryTool", "5"));
  });

  it("names the file it could not write, and stays until that is read", async () => {
    yes.mockResolvedValue({ id: null, left: ["/home/me/.claude/settings.json"] });
    const { promise } = await up();
    act(() => reach?.());
    await userEvent.click(button("agentHookAskYes"));
    expect(await screen.findByText(t("pluginAgentsLeftWhy"))).toBeTruthy();
    expect(screen.getByRole("dialog").textContent).toContain("settings.json");
    await userEvent.click(button("pluginTogetherClose"));
    await expect(promise).resolves.toStrictEqual({ answer: "done" });
  });

  it("asks nothing when it already runs as written", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue({ kind: "settled" });
    await expect(ask()).resolves.toStrictEqual({ answer: "done" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();
  });

  it("needs a click or a key of the person", async () => {
    render(<PluginAsking />);
    await expect(ask("agents.setHook", () => false)).rejects.toMatchObject({ code: "denied" });
    expect(call).not.toHaveBeenCalled();
  });

  it("does not ask again for what the person said no to", async () => {
    const { promise } = await up();
    await userEvent.click(button("pluginWriteNo"));
    await expect(promise).resolves.toStrictEqual({ answer: "declined" });

    await expect(ask()).resolves.toStrictEqual({ answer: "declined" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();
  });
});

describe("a plugin asks for any other step of a hook", () => {
  it("takes it out without a script to read", async () => {
    const { promise } = await up({
      does: "unregisters",
      script: null,
      files: [{ agent: "Claude Code", at: "/home/me/one.json", does: "leaves", raw: null }],
    });
    expect(screen.queryByText(t("pluginRunUnseen"))).toBeNull();
    await userEvent.click(button("agentHookUnregisterYes"));
    await expect(promise).resolves.toStrictEqual({ answer: "done" });
  });

  it.each([
    ["agentHookOriginalPutBackYes", true],
    ["agentHookOriginalPutBackNo", false],
  ] as const)("asks whether each agent gets its own entry back: %s", async (word, back) => {
    const { promise } = await up({
      does: "unregisters",
      script: null,
      files: [{ agent: "Cursor", at: "/home/me/three.json", does: "returns", raw: "bash own.sh" }],
    });
    expect(screen.getByRole("dialog").textContent).toContain(t("pluginHookPutBackAsk"));
    await userEvent.click(button(word));
    await expect(promise).resolves.toStrictEqual({ answer: "done" });
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", back);
  });

  it.each([
    ["makes", "agentHookMake"],
    ["brings", "pluginHookBringsYes"],
  ] as const)("%s one and hands its id alone", async (does, word) => {
    yes.mockResolvedValue({ id: "doc-9", left: [] });
    const { promise } = await up({ does, files: [] }, "agents.createHook");
    expect(screen.getByText(/exit 2/)).toBeTruthy();
    await userEvent.click(button(word));
    await expect(promise).resolves.toStrictEqual({ answer: "done", id: "doc-9" });
  });

  it("warns that one brought will run twice, and who wrote it", async () => {
    await up(
      {
        does: "brings",
        source: "/home/me/.claude/hooks/guard.sh",
        warns: ["third-party", "speaks", "beside"],
        files: [{ agent: "", at: "/home/me/settings.json", does: "stays", raw: null }],
      },
      "agents.createHook",
    );
    const said = screen.getByRole("dialog").textContent ?? "";
    expect(said).toContain("guard.sh");
    expect(said).toContain(fill("agentHookBringTwice", "/home/me/settings.json"));
    for (const word of [
      "agentHookFoundThirdParty",
      "agentHookFoundSpeaks",
      "agentHookFoundBeside",
    ] as const)
      expect(said).toContain(t(word));
  });
});
