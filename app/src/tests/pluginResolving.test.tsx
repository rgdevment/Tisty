import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  callToken: () => "token",
}));

import { pluginCall, pluginLinkedYes } from "../api/plugins";
import { fill, t } from "../locales";
import { handOf } from "../plugins/gesture";
import { proposes, RESOLVE_METHOD } from "../plugins/linkedProposing";
import { forgetNoes } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginLinkedYes);

const AT = "C:/Users/me/.claude/skills/a.md";
const ARGS = { path: "{home}/.claude/skills/a.md", do: "take" };

const looked = (over: Record<string, unknown> = {}) => ({
  kind: "ask",
  ticket: "ticket-1",
  print: "print-1",
  at: AT,
  title: "Voice",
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
  ({ id: "acme", name: "Acme", granted: ["linked.resolve"], hears: [] }) as unknown as OpenPlugin;

const resolve = (args: unknown = ARGS) =>
  proposes(
    plugin(),
    handOf(() => true),
  )[RESOLVE_METHOD].run(args);

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function answer(word: Parameters<typeof t>[0]) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(button(word));
}

beforeEach(() => {
  call.mockReset();
  yes.mockClear();
  forgetNoes();
});
afterEach(cleanup);

describe("a plugin resolves a file that moved", () => {
  it("goes by the permission to resolve, which is not the one to write", () => {
    const method = proposes(
      plugin(),
      handOf(() => true),
    )[RESOLVE_METHOD];

    expect(method.permission).toBe("linked.resolve");
    expect(method.patient).toBe(true);
  });

  it("answers done with no dialog when there is nothing to change", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue({ kind: "settled" });

    await expect(resolve({ path: ARGS.path, do: "loose" })).resolves.toStrictEqual({
      answer: "done",
    });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(call).toHaveBeenCalledExactlyOnceWith(
      "acme",
      RESOLVE_METHOD,
      {
        path: ARGS.path,
        do: "loose",
      },
      "token",
    );
    expect(yes).not.toHaveBeenCalled();
  });

  it("says in the dialog that a take changes the document and keeps its text in the history", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = resolve();

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteTakesTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(fill("pluginWriteInto", "Voice"));
    expect(dialog.textContent).toContain(t("pluginWriteKeptDoc"));
    expect(dialog.textContent).not.toContain(t("pluginWriteKept"));
    expect(dialog.textContent).toContain("old words");
    expect(dialog.textContent).toContain("new words");
    expect(screen.queryByRole("button", { name: t("pluginWriteYes") })).toBeNull();
    await settle();
    await userEvent.click(button("pluginWriteYesTakes"));

    await expect(answered).resolves.toStrictEqual({ answer: "done" });
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");
  });

  it("names the document a take changes even when it has no title, and says nothing of the file's endings", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ title: null, endings: true }));
    const answered = resolve();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(fill("pluginWriteInto", t("untitledDoc")));
    expect(dialog.textContent).not.toContain(t("pluginWriteEndingsToo"));
    await answer("pluginWriteNo");
    await answered;
  });

  it("words a copy put back with its own title and button", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "restores", title: null }));
    const answered = resolve({ path: ARGS.path, do: "restore", n: 1 });

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteRestoresTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(t("pluginWriteKept"));
    expect(dialog.textContent).not.toContain(t("pluginWriteKeptDoc"));
    expect(screen.queryByRole("button", { name: t("pluginWriteYesTakes") })).toBeNull();
    await settle();
    await userEvent.click(button("pluginWriteYesRestores"));

    await expect(answered).resolves.toStrictEqual({ answer: "done" });
  });

  it("answers declined to a no, and changes nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = resolve();

    await answer("pluginWriteNo");

    await expect(answered).resolves.toStrictEqual({ answer: "declined" });
    expect(yes).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not ask again for the very change the person declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = resolve();
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    await expect(resolve()).resolves.toStrictEqual({ answer: "declined" });

    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
