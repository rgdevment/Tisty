import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginAgentsWrite: vi.fn(),
  pluginAgentsHook: vi.fn(),
  pluginAgentsEntry: vi.fn(),
  pluginAgentsTry: vi.fn(),
  pluginProcessYes: vi.fn(),
  callToken: () => "call-1",
}));

import {
  pluginAgentsEntry,
  pluginAgentsHook,
  pluginAgentsTry,
  pluginCall,
  pluginCancel,
  pluginProcessYes,
} from "../api/plugins";
import { fill, t } from "../locales";
import { writesHooks } from "../plugins/agentsProposing";
import { handOf } from "../plugins/gesture";
import { forgetNoes } from "../plugins/noes";
import { runs, TRY_METHOD } from "../plugins/processAsking";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const tries = vi.mocked(pluginAgentsTry);
const entry = vi.mocked(pluginAgentsEntry);
const plugin = {
  id: "acme",
  name: "Acme",
  provenance: "reviewed",
  granted: ["agents.hooks"],
} as unknown as OpenPlugin;

const TRY = {
  ticket: "ticket-1",
  print: "print-1",
  name: "guard.sh",
  with: "/bin/bash",
  script: "#!/bin/sh\nexit 2\n",
  lines: 2,
  seconds: 20,
  distro: null as string | null,
};
const ENTRY = {
  kind: "entry",
  ticket: "ticket-2",
  print: "print-2",
  does: "takes",
  name: "Claude Code",
  at: "/home/me/.claude/settings.json",
  raw: '{\n      "command": "bash own.sh"\n    }',
  script: "/home/me/own.sh",
  codex: false,
};
const RAN = {
  code: 2,
  error: { text: "no", cut: false },
  timedOut: false,
  tookMs: 12,
  needs: null,
};

let reach: (() => void) | undefined;
class Watching {
  constructor(private readonly tell: (all: object[]) => void) {}
  observe() {
    reach = () => this.tell([{ isIntersecting: true, intersectionRatio: 1 }]);
  }
  disconnect() {}
}

const hand = () => handOf(() => true);
const tryIt = (signal?: AbortSignal) => runs(plugin, hand())[TRY_METHOD].run({ id: "h" }, signal);
const button = (word: Parameters<typeof t>[0]) =>
  screen.getByRole<HTMLButtonElement>("button", { name: t(word) });
const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function up(looked: object, ask: () => Promise<unknown>) {
  render(<PluginAsking />);
  call.mockResolvedValue(looked);
  const answered = { promise: ask() };
  await screen.findByRole("dialog");
  await settle();
  return answered;
}

beforeEach(() => {
  vi.stubGlobal("IntersectionObserver", Watching);
  reach = undefined;
  for (const one of [call, tries, entry]) one.mockReset();
  tries.mockResolvedValue(RAN);
  entry.mockResolvedValue({ id: null, left: [] });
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

describe("a plugin asks to try a hook", () => {
  it("runs it only once its script was read to the end, and tells how it ended", async () => {
    const { promise } = await up(TRY, tryIt);
    expect(screen.getByText(fill("pluginHookTriesTitle", "Acme", "guard.sh"))).toBeTruthy();
    expect(screen.getByText(t("agentHookTrySaid"))).toBeTruthy();
    expect(button("pluginRunYes").disabled).toBe(true);
    act(() => reach?.());
    await userEvent.click(button("pluginRunYes"));

    await expect(promise).resolves.toStrictEqual({
      answer: "done",
      code: 2,
      error: { text: "no", cut: false },
      timedOut: false,
      tookMs: 12,
      needs: null,
    });
    expect(tries).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", "call-1");
    expect(pluginProcessYes).not.toHaveBeenCalled();
  });

  it("says in which distribution it runs, and what nothing there could run", async () => {
    tries.mockResolvedValue({ ...RAN, code: null, error: { text: "", cut: false }, needs: "py" });
    const { promise } = await up({ ...TRY, distro: "Ubuntu" }, tryIt);
    expect(screen.getByText(fill("agentHookTrySaidWsl", "Ubuntu"))).toBeTruthy();
    expect(screen.getByText(fill("pluginHookTriesOn", "Ubuntu"))).toBeTruthy();
    act(() => reach?.());
    await userEvent.click(button("pluginRunYes"));
    await expect(promise).resolves.toMatchObject({ answer: "done", code: null, needs: "py" });
  });

  it("asks every time, and never again for a script the person said no to", async () => {
    const first = await up(TRY, tryIt);
    act(() => reach?.());
    await userEvent.click(button("pluginRunYes"));
    await first.promise;
    const second = { promise: tryIt() };
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(button("pluginRunNo"));
    await expect(second.promise).resolves.toMatchObject({ answer: "declined", needs: null });
    await expect(tryIt()).resolves.toMatchObject({ answer: "declined" });
    expect(tries).toHaveBeenCalledTimes(1);
  });

  it("is stopped when the plugin goes away", async () => {
    const halt = new AbortController();
    let end: (why: unknown) => void = () => undefined;
    tries.mockImplementation(
      () =>
        new Promise((_, no) => {
          end = no;
        }),
    );
    const { promise } = await up(TRY, () => tryIt(halt.signal));
    const refused = expect(promise).rejects.toBeInstanceOf(Error);
    act(() => reach?.());
    await userEvent.click(button("pluginRunYes"));
    await vi.waitFor(() => expect(tries).toHaveBeenCalled());
    halt.abort();
    expect(pluginCancel).toHaveBeenCalledWith("acme", "call-1");
    end({ code: "cancelled" });
    await refused;
  });
});

describe("a plugin asks about an agent's own entry", () => {
  const ask = () => writesHooks(plugin, hand())["agents.setHookEntry"].run({}, undefined);

  it("shows the entry and what taking it out costs, and writes on the yes", async () => {
    const { promise } = await up({ ...ENTRY, codex: true }, ask);
    const said = screen.getByRole("dialog").textContent ?? "";
    for (const words of [
      "bash own.sh",
      t("agentHookOriginalAskCost"),
      t("agentHookOriginalAskCodex"),
      fill("agentHookOriginalAskKeeps", ENTRY.script),
    ])
      expect(said).toContain(words);
    await userEvent.click(button("agentHookOriginalYes"));
    await expect(promise).resolves.toStrictEqual({ answer: "done" });
    expect(entry).toHaveBeenCalledExactlyOnceWith("acme", "ticket-2");
    expect(pluginAgentsHook).not.toHaveBeenCalled();
  });

  it.each([
    ["returns", "agentHookOriginalPutBackYes", "pluginEntryReturns"],
    ["forgets", "pluginEntryForgetsYes", "pluginEntryForgets"],
  ] as const)("%s it with words of its own", async (does, word, means) => {
    const { promise } = await up({ ...ENTRY, does }, ask);
    expect(screen.getByText(t(means))).toBeTruthy();
    expect(screen.queryByText(t("agentHookOriginalAskCost"))).toBeNull();
    await userEvent.click(button(word));
    await expect(promise).resolves.toStrictEqual({ answer: "done" });
  });
});
