import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginAgentsYes: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  callToken: () => "token",
}));
const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke }));

import { pluginCall } from "../api/plugins";
import { t } from "../locales";
import { IMPORT_METHOD, importsAgents } from "../plugins/agentsImporting";
import { writesAgents } from "../plugins/agentsProposing";
import { oneGesture } from "../plugins/gesture";
import { KEEP_METHOD, PROPOSE_METHOD, proposes } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import { RUN_METHOD, runs, TRY_METHOD } from "../plugins/processAsking";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);

const tistys = { id: "agents", name: "Agents", granted: [], hears: [], together: true };
// The id, the name and the review of Tisty's own, but not judged by Rust to be one.
const passing = {
  id: "agents",
  name: "Agents",
  granted: [],
  hears: [],
  provenance: "reviewedToChangeTisty",
};

const file = { at: "~/.claude/CLAUDE.md", title: "Voice", does: "changes", onlyEndings: false };
const lines = [{ side: "file", text: "new words" }];
const ticket = { ticket: "ticket-1", print: "the-very-same" };
const agents = {
  ...ticket,
  kind: "agents",
  does: "applies",
  title: "Voice",
  to: null,
  loses: [],
  loose: [],
  untouched: [],
  everywhere: false,
  rule: null,
  files: [{ ...file, assistant: "Claude", lines, endings: false }],
};
const write = { ...ticket, ...file, kind: "ask", lines, endings: false };
const script = { ...ticket, name: "a.sh", with: "bash", script: "echo hi", lines: 1, seconds: 9 };
const change = { changes: [{ path: "{home}/a.md", do: "write", doc: "doc-1" }] };

type Way = {
  readonly name: string;
  readonly no: Parameters<typeof t>[0];
  readonly looked: unknown;
  readonly ask: (plugin: OpenPlugin, hand: ReturnType<typeof oneGesture>) => Promise<unknown>;
};

const WAYS: readonly Way[] = [
  {
    name: "a rule made in Agents",
    no: "pluginWriteNo",
    looked: agents,
    ask: (plugin, hand) => writesAgents(plugin, hand)["agents.createRule"].run({ to: "global" }),
  },
  {
    name: "a file of an agent settled",
    no: "pluginWriteNo",
    looked: write,
    ask: (plugin, hand) => proposes(plugin, hand)[KEEP_METHOD].run({ id: "a", keep: "tisty" }),
  },
  {
    name: "agent files brought in",
    no: "agentsNotNow",
    looked: null,
    ask: (plugin, hand) => importsAgents(plugin, hand)[IMPORT_METHOD].run({}),
  },
  {
    name: "a linked file",
    no: "pluginWriteNo",
    looked: write,
    ask: (plugin, hand) => proposes(plugin, hand)[PROPOSE_METHOD].run(change),
  },
  {
    name: "a script",
    no: "pluginRunNo",
    looked: script,
    ask: (plugin, hand) => runs(plugin, hand)[RUN_METHOD].run({}),
  },
  {
    name: "a hook tried",
    no: "pluginRunNo",
    looked: { ...script, distro: null },
    ask: (plugin, hand) => runs(plugin, hand)[TRY_METHOD].run({ id: "a" }),
  },
];

async function saysNo(no: Way["no"]) {
  await screen.findByRole("dialog");
  await act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));
  await userEvent.click(await screen.findByRole("button", { name: t(no) }));
}

beforeEach(() => {
  forgetNoes();
  call.mockReset();
  tauri.invoke.mockReset();
  tauri.invoke.mockImplementation(async (command: string) =>
    command === "agents_look"
      ? {
          consented: true,
          allOn: true,
          folder: "f",
          asks: false,
          assistants: [],
          both: [],
          loose: [],
          unled: [],
        }
      : null,
  );
});
afterEach(cleanup);

describe.each(WAYS)("the person's no to $name", ({ no, looked, ask }) => {
  const askedAndRefused = async (plugin: unknown, times: number) => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked);
    const hand = oneGesture();
    for (let n = 0; n < times; n += 1) {
      hand.made();
      const answered = ask(plugin as OpenPlugin, hand);
      await saysNo(no);
      await expect(answered).resolves.toMatchObject({ answer: "declined" });
    }
    return hand;
  };

  it("counts for that time alone in one of Tisty's own, however many there were", async () => {
    await askedAndRefused(tistys, NOES_IN_A_ROW + 1);

    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW + 1);
  });

  it("asks nothing in one of Tisty's own without the person's press, nor twice with one", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked);
    const hand = oneGesture();
    await expect(ask(tistys as unknown as OpenPlugin, hand)).rejects.toMatchObject({
      code: "denied",
    });
    expect(call).not.toHaveBeenCalled();

    hand.made();
    const answered = ask(tistys as unknown as OpenPlugin, hand);
    await saysNo(no);
    await answered;
    await expect(ask(tistys as unknown as OpenPlugin, hand)).rejects.toMatchObject({
      code: "denied",
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("is kept for any other, though it says it is one of them", async () => {
    // What is brought in has no print of its own, so only the noes in a row hold it back.
    const hand = await askedAndRefused(passing, looked === null ? NOES_IN_A_ROW : 1);

    hand.made();
    await expect(ask(passing as unknown as OpenPlugin, hand)).resolves.toMatchObject({
      answer: "declined",
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
