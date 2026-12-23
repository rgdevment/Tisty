import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  pluginAgentsYes: vi.fn(async () => undefined),
  callToken: () => "token",
}));

import { pluginAgentsYes, pluginCall, pluginLinkedYes } from "../api/plugins";
import { fill, t } from "../locales";
import { handOf } from "../plugins/gesture";
import { KEEP_METHOD, proposes } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const agentsYes = vi.mocked(pluginAgentsYes);
const linkedYes = vi.mocked(pluginLinkedYes);

const AT = "~/.claude/CLAUDE.md";
const ARGS = { id: "doc-1", at: AT, keep: "file" };

const looked = (over: Record<string, unknown> = {}) => ({
  kind: "ask",
  ticket: "ticket-1",
  print: "print-1",
  at: AT,
  title: "Rules",
  does: "takes",
  lines: [
    { side: "tisty", text: "old words" },
    { side: "file", text: "new words" },
  ],
  onlyEndings: false,
  endings: false,
  ...over,
});

const plugin = (): OpenPlugin =>
  ({ id: "acme", name: "Acme", granted: ["agents.resolve"], hears: [] }) as unknown as OpenPlugin;

const keep = (args: unknown = ARGS, allowed: () => boolean = () => true) =>
  proposes(plugin(), handOf(allowed))[KEEP_METHOD].run(args);

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function answer(word: Parameters<typeof t>[0]) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(button(word));
}

beforeEach(() => {
  call.mockReset();
  agentsYes.mockClear();
  linkedYes.mockClear();
  forgetNoes();
});
afterEach(cleanup);

describe("a plugin keeps a side of an agent's file", () => {
  it("goes by the permission to resolve an agent's file and waits for the person", () => {
    const method = proposes(
      plugin(),
      handOf(() => true),
    )[KEEP_METHOD];

    expect(KEEP_METHOD).toBe("agents.keep");
    expect(method.permission).toBe("agents.resolve");
    expect(method.patient).toBe(true);
  });

  it("calls the yes of Agents and never the one of the linked files, then answers done", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = keep();

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteTakesTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(AT);
    expect(dialog.textContent).toContain("old words");
    expect(dialog.textContent).toContain("new words");
    await settle();
    await userEvent.click(button("pluginWriteYesTakes"));

    const reply = await answered;
    expect(reply).toStrictEqual({ answer: "done" });
    expect(JSON.stringify(reply)).not.toMatch(/ticket|print|words/);
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", KEEP_METHOD, ARGS, "token");
    expect(agentsYes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");
    expect(linkedYes).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("says when a file is longer than what is shown, and counts no lines then", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "changes", cut: true }));
    const answered = keep({ ...ARGS, keep: "tisty" });

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(t("pluginWriteCut"));
    expect(dialog.textContent).not.toContain(fill("pluginWriteCount", "2"));
    await answer("pluginWriteYes");
    await expect(answered).resolves.toStrictEqual({ answer: "done" });
  });

  it("shows all of a file too long to compare and waits for its end", async () => {
    const watched: ((all: unknown[]) => void)[] = [];
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        constructor(tell: (all: unknown[]) => void) {
          watched.push(tell);
        }
        observe() {}
        disconnect() {}
      },
    );
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ lines: [], cut: true, whole: "first line\nlast line" }));
    const answered = keep();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(t("pluginWriteWhole"));
    expect(screen.getByRole("region", { name: t("agentChoiceWhole") }).textContent).toContain(
      "last line",
    );
    expect(dialog.textContent).not.toContain(t("pluginWriteCut"));
    await settle();
    expect((button("pluginWriteYesTakes") as HTMLButtonElement).disabled).toBe(true);
    expect(dialog.textContent).toContain(t("pluginWriteWholeUnseen"));
    act(() => {
      for (const tell of watched) tell([{ isIntersecting: true, intersectionRatio: 1 }]);
    });
    await userEvent.click(button("pluginWriteYesTakes"));
    await expect(answered).resolves.toStrictEqual({ answer: "done" });
    vi.unstubAllGlobals();
  });

  it("words the file taking the document's text and a copy put back as the dialog of each", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "changes" }));
    const changes = keep({ ...ARGS, keep: "tisty" });
    await screen.findByRole("dialog", { name: fill("pluginWriteChangesTitle", "Acme") });
    await settle();
    await userEvent.click(button("pluginWriteYes"));
    await expect(changes).resolves.toStrictEqual({ answer: "done" });

    call.mockResolvedValue(looked({ does: "restores", title: null, ticket: "ticket-2" }));
    const restores = keep({ ...ARGS, keep: "copy", copy: 1 });
    await screen.findByRole("dialog", { name: fill("pluginWriteRestoresTitle", "Acme") });
    await settle();
    await userEvent.click(button("pluginWriteYesRestores"));
    await expect(restores).resolves.toStrictEqual({ answer: "done" });

    expect(agentsYes).toHaveBeenNthCalledWith(1, "acme", "ticket-1");
    expect(agentsYes).toHaveBeenNthCalledWith(2, "acme", "ticket-2");
    expect(linkedYes).not.toHaveBeenCalled();
  });

  it("answers declined to a no, and keeps nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = keep();

    await answer("pluginWriteNo");

    await expect(answered).resolves.toStrictEqual({ answer: "declined" });
    expect(agentsYes).not.toHaveBeenCalled();
    expect(linkedYes).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not ask again for the very change the person declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = keep();
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    await expect(keep()).resolves.toStrictEqual({ answer: "declined" });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(agentsYes).not.toHaveBeenCalled();
  });

  it("asks again when the change differs from the one declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = keep();
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(looked({ print: "print-2", ticket: "ticket-2" }));
    const again = keep();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(button("pluginWriteYesTakes"));

    await expect(again).resolves.toStrictEqual({ answer: "done" });
    expect(agentsYes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-2");
  });

  it("says declined with nothing asked after so many noes in a row", async () => {
    render(<PluginAsking />);
    for (let n = 0; n < NOES_IN_A_ROW; n++) {
      call.mockResolvedValue(looked({ print: `print-${n}`, ticket: `ticket-${n}` }));
      const refused = keep();
      await answer("pluginWriteNo");
      await expect(refused).resolves.toStrictEqual({ answer: "declined" });
    }
    call.mockClear();

    await expect(keep()).resolves.toStrictEqual({ answer: "declined" });

    expect(call).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(agentsYes).not.toHaveBeenCalled();
  });

  it("is the only method of Agents that asks, under its new name alone", () => {
    const methods = Object.keys(
      proposes(
        plugin(),
        handOf(() => true),
      ),
    );

    expect(methods.filter((name) => name.startsWith("agents."))).toEqual(["agents.keep"]);
  });

  it("answers done with no dialog when both sides already say the same", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue({ kind: "settled" });

    await expect(keep()).resolves.toStrictEqual({ answer: "done" });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(agentsYes).not.toHaveBeenCalled();
    expect(linkedYes).not.toHaveBeenCalled();
  });

  it("asks before Tisty keeps up a file that already says the same, with no lines to read", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "keeps", lines: [{ side: "same", text: "kept line" }] }));
    const answered = keep({ ...ARGS, keep: "tisty" });

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteKeepsTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(t("pluginWriteKeeps"));
    expect(dialog.textContent).not.toContain("kept line");
    expect(agentsYes).not.toHaveBeenCalled();
    await answer("pluginWriteYesKeeps");

    await expect(answered).resolves.toStrictEqual({ answer: "done" });
    expect(agentsYes).toHaveBeenCalledTimes(1);
  });

  it("refuses outside a command, before it asks Rust anything", async () => {
    await expect(keep(ARGS, () => false)).rejects.toMatchObject({ code: "denied" });

    expect(call).not.toHaveBeenCalled();
    expect(agentsYes).not.toHaveBeenCalled();
  });

  it("refuses when the command ended while Rust looked, and shows nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const allowed = vi.fn().mockReturnValueOnce(true).mockReturnValue(false);

    await expect(keep(ARGS, allowed)).rejects.toMatchObject({ code: "denied" });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(agentsYes).not.toHaveBeenCalled();
  });

  it("stays open and says so when the yes could not be done, and the no after it still answers declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    agentsYes.mockRejectedValueOnce({ code: "changed" });
    const answered = keep();
    await answer("pluginWriteYesTakes");

    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoChanged"));
    await userEvent.click(button("close"));

    await expect(answered).resolves.toStrictEqual({ answer: "declined" });
    expect(linkedYes).not.toHaveBeenCalled();
  });
});
