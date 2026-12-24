import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { NUMBERS } from "../plugins/api";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  pluginAgentsYes: vi.fn(async () => undefined),
  callToken: () => "token",
}));

import { pluginCall, pluginLinkedYes } from "../api/plugins";
import { fill, t } from "../locales";
import { handOf } from "../plugins/gesture";
import { ASK_METHOD, asksTargets, forgetDeclined } from "../plugins/linkedAsking";
import { PROPOSE_METHOD, proposes } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginLinkedYes);

const AT = "C:/Users/me/.claude/skills/a.md";
const PATH = "{home}/.claude/skills/a.md";
const ARGS = { changes: [{ path: PATH, do: "write", doc: "doc-1" }] };
const DELETE = { changes: [{ path: PATH, do: "delete" }] };
const ended = (answer: "done" | "declined" | "changed" | "failed") => ({
  answer,
  items: [{ path: PATH, answer }],
});

const looked = (over: Record<string, unknown> = {}) => ({
  kind: "ask",
  ticket: "ticket-1",
  print: "print-1",
  at: AT,
  title: "Voice",
  does: "changes",
  lines: [
    { side: "same", text: "kept line" },
    { side: "tisty", text: "old line" },
    { side: "file", text: "new line" },
  ],
  onlyEndings: false,
  endings: false,
  ...over,
});

const plugin = (): OpenPlugin =>
  ({
    id: "acme",
    name: "Acme",
    granted: ["linked.write"],
    hears: [],
  }) as unknown as OpenPlugin;

const propose = (
  args: unknown = ARGS,
  { allowed = () => true, signal = undefined } = {} as {
    allowed?: () => boolean;
    signal?: AbortSignal;
  },
) => proposes(plugin(), handOf(allowed))[PROPOSE_METHOD].run(args, signal);

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

// The person looks, waits for the buttons to count, and presses one.
async function answer(word: Parameters<typeof t>[0]) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(button(word));
}

// A change that differs from the others by its print alone.
const another = (n: number) => looked({ ticket: `ticket-${n}`, print: `print-${n}` });

beforeEach(() => {
  call.mockReset();
  yes.mockClear();
  yes.mockResolvedValue(undefined);
  forgetNoes();
  forgetDeclined();
});
afterEach(cleanup);

describe("a plugin proposes a file outside Tisty", () => {
  it("answers done with no dialog when the file already says so", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue({ kind: "settled" });

    await expect(propose()).resolves.toStrictEqual(ended("done"));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", PROPOSE_METHOD, ARGS, "token");
    expect(yes).not.toHaveBeenCalled();
  });

  it("shows the person the path, the document and the lines, and tells the plugin only the answer", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = propose();

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteChangesTitle", "Acme"),
    });
    expect(dialog.closest(".tisty-own")).not.toBeNull();
    expect(dialog.textContent).toContain(AT);
    expect(dialog.textContent).toContain(fill("pluginWriteFrom", "Voice"));
    for (const line of ["kept line", "old line", "new line"])
      expect(dialog.textContent).toContain(line);
    await settle();
    await userEvent.click(button("pluginWriteYes"));

    const reply = await answered;
    expect(reply).toStrictEqual(ended("done"));
    expect(JSON.stringify(reply)).not.toMatch(/ticket|print|line|C:/);
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("leaves the document out when the proposal has none to name", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ title: null }));
    const answered = propose();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).not.toContain(fill("pluginWriteFrom", ""));
    await settle();
    await userEvent.click(button("pluginWriteNo"));
    await answered;
  });

  it("answers declined to a no, and writes nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = propose();

    await answer("pluginWriteNo");

    await expect(answered).resolves.toStrictEqual(ended("declined"));
    expect(yes).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("answers declined to the same change again without asking the person", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = propose();
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    await expect(propose()).resolves.toStrictEqual(ended("declined"));

    expect(call).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("asks again when the change differs from the one declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = propose();
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(another(2));
    const second = propose();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginWriteYes");

    await expect(second).resolves.toStrictEqual(ended("done"));
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-2");
  });

  it("asks nothing more of Rust after so many noes in a row", async () => {
    render(<PluginAsking />);
    for (let n = 1; n <= NOES_IN_A_ROW; n++) {
      call.mockResolvedValue(another(n));
      const answered = propose();
      await answer("pluginWriteNo");
      await expect(answered).resolves.toStrictEqual(ended("declined"));
    }
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);

    call.mockResolvedValue(another(99));
    await expect(propose()).resolves.toStrictEqual(ended("declined"));
    await expect(propose(DELETE)).resolves.toStrictEqual(ended("declined"));

    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("starts counting again after a yes", async () => {
    render(<PluginAsking />);
    const asked = async (n: number, word: Parameters<typeof t>[0]) => {
      call.mockResolvedValue(another(n));
      const answered = propose();
      await answer(word);
      await answered;
    };
    await asked(1, "pluginWriteNo");
    await asked(2, "pluginWriteNo");
    await asked(3, "pluginWriteYes");
    await asked(4, "pluginWriteNo");
    await asked(5, "pluginWriteNo");
    expect(call).toHaveBeenCalledTimes(5);

    call.mockResolvedValue(another(6));
    const sixth = propose();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginWriteNo");
    await sixth;
    expect(call).toHaveBeenCalledTimes(6);
  });

  it("does not count a plugin that goes away as a no", async () => {
    render(<PluginAsking />);
    const halt = new AbortController();
    call.mockResolvedValue(looked());
    const gone = propose(ARGS, { signal: halt.signal });
    await screen.findByRole("dialog");
    act(() => halt.abort());
    await expect(gone).resolves.toStrictEqual(ended("declined"));
    expect(screen.queryByRole("dialog")).toBeNull();

    const again = propose();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginWriteYes");
    await expect(again).resolves.toStrictEqual(ended("done"));
  });

  it("is refused while the plugin is out of sight, before Rust is asked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());

    await expect(propose(ARGS, { allowed: () => false })).rejects.toMatchObject({
      code: "denied",
    });

    expect(call).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("refuses a second call of the plugin while one is open", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = propose();
    await screen.findByRole("dialog");

    await expect(propose()).rejects.toMatchObject({ code: "busy" });

    await answer("pluginWriteNo");
    await first;
  });

  it("refuses a proposal while the plugin has a question open, and the other way round", async () => {
    render(<PluginAsking />);
    const asking = () =>
      asksTargets(
        plugin(),
        handOf(() => true),
      )[ASK_METHOD];
    call.mockResolvedValueOnce([{ pattern: "{home}/a", at: "C:/a", approved: false, inside: [] }]);
    const targets = asking().run({});
    await screen.findByRole("dialog");
    await expect(propose()).rejects.toMatchObject({ code: "busy" });
    await settle();
    await userEvent.click(screen.getByRole("button", { name: t("pluginTargetsNo") }));
    await targets;

    call.mockResolvedValue(looked());
    const proposal = propose();
    await screen.findByRole("dialog");
    await expect(asking().run({})).rejects.toMatchObject({ code: "busy" });
    await answer("pluginWriteNo");
    await proposal;
  });

  it("stays open and says so when the yes could not be done", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockRejectedValueOnce({ code: "changed" });
    const answered = propose();
    await answer("pluginWriteYes");

    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoChanged"));
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(within(screen.getByRole("dialog")).getAllByRole("button")).toEqual([button("close")]);
    expect(document.activeElement).toBe(button("close"));
    await userEvent.click(button("close"));
    await expect(answered).resolves.toEqual({ ...ended("changed"), answer: "failed" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("says that nothing was touched when the yes can no longer be done", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockRejectedValueOnce({ code: "notDone" });
    const answered = propose();
    await answer("pluginWriteYes");

    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoNotDone"));
    await userEvent.keyboard("{Escape}");
    await expect(answered).resolves.toEqual(ended("failed"));
  });

  it("does not silence the change of a yes that failed, but counts the no after it", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockRejectedValueOnce({ code: "changed" });
    const failed = propose().catch((problem: unknown) => problem);
    await answer("pluginWriteYes");
    await screen.findByRole("alert");
    await userEvent.click(button("close"));
    await failed;

    const again = propose();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginWriteNo");
    await expect(again).resolves.toStrictEqual(ended("declined"));
    await expect(propose()).resolves.toStrictEqual(ended("declined"));
    expect(call).toHaveBeenCalledTimes(3);

    call.mockResolvedValue(another(3));
    const third = propose();
    await answer("pluginWriteNo");
    await third;
    await expect(propose()).resolves.toStrictEqual(ended("declined"));
    expect(call).toHaveBeenCalledTimes(4);
  });

  it("lets the person say yes again after a yes that failed", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockRejectedValueOnce({ code: "notWritten" });
    const answered = propose();
    await answer("pluginWriteYes");
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoNotWritten"));

    await userEvent.click(button("pluginWriteYes"));

    await expect(answered).resolves.toStrictEqual(ended("done"));
    expect(yes).toHaveBeenCalledTimes(2);
  });

  it("says how many lines change, and that every line ends another way when it does", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ endings: true }));
    const answered = propose();
    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(fill("pluginWriteCount", "2"));
    expect(dialog.textContent).toContain(t("pluginWriteEndingsToo"));
    await answer("pluginWriteNo");
    await answered;
  });

  it("asks to look after a file that already says the same, with no lines to read", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({ does: "adopts", lines: [{ side: "same", text: "kept line" }] }),
    );
    const answered = propose();
    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginWriteAdoptsTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(t("pluginWriteAdopts"));
    expect(dialog.textContent).not.toContain("kept line");
    await answer("pluginWriteYesAdopts");
    await expect(answered).resolves.toStrictEqual(ended("done"));
  });

  it("shows nothing when the command ended while Rust looked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const allowed = vi.fn().mockReturnValueOnce(true).mockReturnValue(false);
    const late = proposes(plugin(), handOf(allowed))[PROPOSE_METHOD].run(ARGS);
    await expect(late).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("takes no answer, yes or no, before the person could see the question", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = propose();

    await screen.findByRole("dialog");
    expect(document.activeElement).toBe(screen.getByRole("heading"));
    expect((button("pluginWriteYes") as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(button("pluginWriteYes"));
    await userEvent.click(button("pluginWriteNo"));
    await userEvent.keyboard("{Escape}");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(yes).not.toHaveBeenCalled();

    await settle();
    expect((button("pluginWriteYes") as HTMLButtonElement).disabled).toBe(false);
    await userEvent.click(button("pluginWriteYes"));
    await expect(answered).resolves.toStrictEqual(ended("done"));
  });

  it("words a file to be made and a file to be deleted each in its own way", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "makes" }));
    const makes = propose();
    expect(
      await screen.findByRole("dialog", { name: fill("pluginWriteMakesTitle", "Acme") }),
    ).toBeTruthy();
    await answer("pluginWriteYes");
    await makes;

    call.mockResolvedValue(
      looked({ does: "removes", title: null, ticket: "ticket-2", print: "print-2" }),
    );
    const removes = propose(DELETE);
    expect(
      await screen.findByRole("dialog", { name: fill("pluginWriteRemovesTitle", "Acme") }),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("pluginWriteYes") })).toBeNull();
    await answer("pluginWriteYesRemoves");

    await expect(removes).resolves.toStrictEqual(ended("done"));
    expect(yes).toHaveBeenLastCalledWith("acme", "ticket-2");
  });

  it("says only the line endings change, instead of showing lines that read the same", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({ onlyEndings: true, lines: [{ side: "same", text: "kept line" }] }),
    );
    const answered = propose();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(t("pluginWriteEndings"));
    expect(dialog.textContent).not.toContain("kept line");
    await settle();
    await userEvent.click(button("pluginWriteNo"));
    await answered;
  });

  it("shows the lines when more than the endings change", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = propose();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).not.toContain(t("pluginWriteEndings"));
    await settle();
    await userEvent.click(button("pluginWriteNo"));
    await answered;
  });

  it.each(["unfit", "too-big", "missing", "denied", "invalid"] as const)(
    "throws the %s refusal of a change asked alone, with no dialog",
    async (code) => {
      render(<PluginAsking />);
      call.mockRejectedValue({ code: NUMBERS[code], message: code });

      await expect(propose()).rejects.toMatchObject({ code });

      expect(screen.queryByRole("dialog")).toBeNull();
    },
  );

  it.each([
    ["no changes field", { path: PATH, do: "write", doc: "doc-1" }],
    ["changes that are not a list", { changes: "all" }],
    ["no arguments", null],
  ])("answers invalid to %s once there is nothing to ask", async (_case, args) => {
    call.mockResolvedValue({ kind: "settled" });

    await expect(propose(args)).rejects.toMatchObject({ code: "invalid" });
  });

  it("goes by the permission to write, and runs no clock", () => {
    const method = proposes(
      plugin(),
      handOf(() => true),
    )[PROPOSE_METHOD];

    expect(method.permission).toBe("linked.write");
    expect(method.patient).toBe(true);
  });
});
