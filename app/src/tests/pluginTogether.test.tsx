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

import { pluginCall, pluginLinkedYes } from "../api/plugins";
import { fill, t } from "../locales";
import { handOf } from "../plugins/gesture";
import { forgetDeclined } from "../plugins/linkedAsking";
import { PROPOSE_METHOD, proposes, RESOLVE_METHOD } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginLinkedYes);

const path = (n: number) => `{home}/.claude/skills/f${n}.md`;
const at = (n: number) => `C:/Users/me/.claude/skills/f${n}.md`;

const among = (n: number, over: Record<string, unknown> = {}) => ({
  path: path(n),
  kind: "ask",
  ticket: `ticket-${n}`,
  print: `print-${n}`,
  at: at(n),
  title: `Doc ${n}`,
  does: "changes",
  lines: [{ side: "file", text: `line of ${n}` }],
  onlyEndings: false,
  endings: false,
  ...over,
});

const settled = (n: number) => ({ path: path(n), kind: "settled" });
const refused = (n: number, why: string) => ({ path: path(n), kind: "refused", why });
const together = (...files: unknown[]) => ({ kind: "together", files });
const wishes = (...ns: number[]) => ({
  changes: ns.map((n) => ({ path: path(n), do: "write", doc: "doc-1" })),
});
const ended = (n: number, answer: string) => ({ path: path(n), answer });
const alone = (n: number, answer: string) => ({ answer, items: [ended(n, answer)] });

const plugin = (): OpenPlugin =>
  ({
    id: "acme",
    name: "Acme",
    granted: ["linked.write", "linked.resolve"],
    hears: [],
  }) as unknown as OpenPlugin;

const propose = (args: unknown, signal?: AbortSignal) =>
  proposes(
    plugin(),
    handOf(() => true),
  )[PROPOSE_METHOD].run(args, signal);

const single = (n: number) => ({
  kind: "ask",
  ticket: `ticket-${n}`,
  print: `print-${n}`,
  at: at(n),
  title: "Voice",
  does: "changes",
  lines: [{ side: "file", text: "new line" }],
  onlyEndings: false,
  endings: false,
});

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });
const yesOf = (marked: number) =>
  screen.getByRole("button", { name: fill("pluginTogetherYes", String(marked)) });

const whyOf = (one: Element) =>
  document.getElementById(one.getAttribute("aria-describedby") ?? "")?.textContent;

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function answer(name: string) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(screen.getByRole("button", { name }));
}

const yesButton = (marked: number) => fill("pluginTogetherYes", String(marked));
const noButton = () => t("pluginWriteNo");

beforeEach(() => {
  call.mockReset();
  yes.mockReset();
  yes.mockResolvedValue(undefined);
  forgetNoes();
  forgetDeclined();
});
afterEach(cleanup);

describe("a plugin proposes several files in one question", () => {
  it("shows one dialog with every file, its path and what it does", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      together(among(1), among(2, { does: "makes" }), among(3, { does: "removes", title: null })),
    );
    const answered = propose(wishes(1, 2, 3));

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginTogetherTitle", "Acme", "3"),
    });
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
    for (const n of [1, 2, 3]) expect(dialog.textContent).toContain(at(n));
    expect(dialog.textContent).toContain(fill("pluginTogetherChanges", "Doc 1"));
    expect(dialog.textContent).toContain(fill("pluginTogetherMakes", "Doc 2"));
    expect(dialog.textContent).toContain(t("pluginTogetherRemoves"));
    const boxes = screen.getAllByRole("checkbox") as HTMLInputElement[];
    expect(boxes.map((one) => one.checked)).toEqual([true, true, true]);
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", PROPOSE_METHOD, wishes(1, 2, 3), "token");

    await answer(yesButton(3));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "done"), ended(3, "done")],
    });
    expect(yes.mock.calls).toEqual([
      ["acme", "ticket-1"],
      ["acme", "ticket-2"],
      ["acme", "ticket-3"],
    ]);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("promises a copy only for a file that was there", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1, { does: "makes" }), among(2)));
    const answered = propose(wishes(1, 2));

    await screen.findByRole("dialog");
    const [made, changed] = screen.getAllByRole("listitem");
    expect(made.textContent).toContain("line of 1");
    expect(made.textContent).not.toContain(t("pluginWriteKept"));
    expect(changed.textContent).toContain(t("pluginWriteKept"));

    await answer(noButton());
    await answered;
  });

  it("writes only the marked files, answers declined for the one left out and does not ask for it again", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2), among(3)));
    const answered = propose(wishes(1, 2, 3));
    await screen.findByRole("dialog");
    await settle();

    await userEvent.click(screen.getAllByRole("checkbox")[1]);
    await userEvent.click(yesOf(2));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "declined"), ended(3, "done")],
    });
    expect(yes.mock.calls).toEqual([
      ["acme", "ticket-1"],
      ["acme", "ticket-3"],
    ]);

    call.mockResolvedValue(together(among(2, { ticket: "ticket-22" })));
    await expect(propose(wishes(2))).resolves.toStrictEqual({
      answer: "declined",
      items: [ended(2, "declined")],
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(call).toHaveBeenCalledTimes(2);
  });

  it("takes no button before the dialog settles", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    const answered = propose(wishes(1, 2));

    await screen.findByRole("dialog");
    expect((yesOf(2) as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(yesOf(2));
    await userEvent.click(button("pluginWriteNo"));
    await userEvent.keyboard("{Escape}");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(yes).not.toHaveBeenCalled();

    await settle();
    await userEvent.click(yesOf(2));
    await expect(answered).resolves.toMatchObject({ answer: "done" });
  });

  it("opens at its title, where no key meant for what was there before marks a file or answers", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    const answered = propose(wishes(1, 2));
    await screen.findByRole("dialog");
    await settle();

    await userEvent.keyboard("{Enter} a{Enter} ");

    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole("heading"));
    const boxes = screen.getAllByRole("checkbox") as HTMLInputElement[];
    expect(boxes.map((one) => one.checked)).toEqual([true, true]);
    expect(yes).not.toHaveBeenCalled();
    await answer(noButton());
    await answered;
  });

  it("disables the yes when no file is marked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    const answered = propose(wishes(1, 2));
    await screen.findByRole("dialog");
    await settle();

    for (const box of screen.getAllByRole("checkbox")) await userEvent.click(box);

    expect((yesOf(0) as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(yesOf(0));
    expect(yes).not.toHaveBeenCalled();
    await userEvent.click(button("pluginWriteNo"));
    await answered;
  });

  it("answers declined for all to a no, counts it as one no and does not ask for the same changes again", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2), among(3)));
    const answered = propose(wishes(1, 2, 3));

    await answer(noButton());

    await expect(answered).resolves.toStrictEqual({
      answer: "declined",
      items: [ended(1, "declined"), ended(2, "declined"), ended(3, "declined")],
    });
    expect(yes).not.toHaveBeenCalled();

    call.mockResolvedValue(
      together(
        among(1, { ticket: "t-1" }),
        among(2, { ticket: "t-2" }),
        among(3, { ticket: "t-3" }),
      ),
    );
    await expect(propose(wishes(1, 2, 3))).resolves.toMatchObject({ answer: "declined" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(call).toHaveBeenCalledTimes(2);
  });

  it("counts the no of several files once, so the plugin stops at the third", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    const first = propose(wishes(1, 2));
    await answer(noButton());
    await first;
    for (let n = 11; n < 11 + NOES_IN_A_ROW - 1; n++) {
      call.mockResolvedValue(single(n));
      const next = propose(wishes(n));
      await answer(noButton());
      await expect(next).resolves.toStrictEqual(alone(n, "declined"));
    }
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);

    call.mockResolvedValue(together(among(30), among(31)));
    await expect(propose(wishes(30, 31))).resolves.toStrictEqual({
      answer: "declined",
      items: [ended(30, "declined"), ended(31, "declined")],
    });
    await expect(
      proposes(
        plugin(),
        handOf(() => true),
      )[RESOLVE_METHOD].run({
        changes: [{ path: path(32), keep: "neither" }],
      }),
    ).resolves.toStrictEqual({ answer: "declined", items: [ended(32, "declined")] });
    await expect(propose(wishes(33))).resolves.toStrictEqual(alone(33, "declined"));
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("keeps settled and refused files in the answer and out of the dialog", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      together(
        settled(1),
        refused(2, "unfit"),
        among(3),
        refused(4, "too-big"),
        refused(5, "missing"),
        refused(6, "denied"),
        refused(7, "something-else"),
        among(8),
      ),
    );
    const answered = propose(wishes(1, 2, 3, 4, 5, 6, 7, 8));

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginTogetherTitle", "Acme", "2"),
    });
    expect(screen.getAllByRole("checkbox")).toHaveLength(2);
    for (const n of [1, 2, 4, 5, 6, 7]) expect(dialog.textContent).not.toContain(at(n));
    for (const n of [3, 8]) expect(dialog.textContent).toContain(at(n));
    await answer(yesButton(2));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [
        ended(1, "done"),
        ended(2, "unfit"),
        ended(3, "done"),
        ended(4, "too-big"),
        ended(5, "missing"),
        ended(6, "denied"),
        ended(7, "failed"),
        ended(8, "done"),
      ],
    });
    expect(yes).toHaveBeenCalledTimes(2);
  });

  it("answers with no dialog when nothing is left to ask", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(settled(1), settled(2)));
    await expect(propose(wishes(1, 2))).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "done")],
    });

    for (let n = 0; n < NOES_IN_A_ROW + 1; n++) {
      call.mockResolvedValue(together(refused(1, "unfit"), refused(2, "too-big")));
      await expect(propose(wishes(1, 2))).resolves.toStrictEqual({
        answer: "declined",
        items: [ended(1, "unfit"), ended(2, "too-big")],
      });
    }
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();

    call.mockResolvedValue(together(settled(1), among(2)));
    const asked = propose(wishes(1, 2));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer(noButton());
    await asked;
  });

  it("says which files were not written, closes with the rest written and answers changed and failed", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2), among(3)));
    yes.mockImplementation(async (_plugin, ticket) => {
      if (ticket === "ticket-2") throw { code: "changed" };
      if (ticket === "ticket-3") throw { code: "notWritten" };
    });
    const answered = propose(wishes(1, 2, 3));

    await answer(yesButton(3));

    const dialog = await screen.findByRole("dialog", { name: t("pluginTogetherLeft") });
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginTogetherLeftWhy"));
    expect(dialog.textContent).toContain(at(2));
    expect(dialog.textContent).toContain(at(3));
    expect(dialog.textContent).not.toContain(at(1));
    expect(screen.queryByRole("checkbox")).toBeNull();
    await userEvent.click(button("pluginTogetherClose"));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "changed"), ended(3, "failed")],
    });
    expect(screen.queryByRole("dialog")).toBeNull();

    call.mockResolvedValue(together(among(2, { ticket: "ticket-22" })));
    const again = propose(wishes(2));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer(noButton());
    await again;
  });

  it("holds the keyboard once it says what was not written, so Escape closes it", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    yes.mockRejectedValue({ code: "changed" });
    const answered = propose(wishes(1, 2));
    await answer(yesButton(2));
    await screen.findByRole("dialog", { name: t("pluginTogetherLeft") });

    expect(document.activeElement).toBe(button("pluginTogetherClose"));
    await userEvent.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).toBeNull();
    await expect(answered).resolves.toMatchObject({ answer: "declined" });
  });

  it("answers declined when every marked file failed, and does not count it as a no", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    yes.mockRejectedValue({ code: "changed" });
    const answered = propose(wishes(1, 2));
    await answer(yesButton(2));
    await screen.findByRole("dialog", { name: t("pluginTogetherLeft") });
    await userEvent.click(button("pluginTogetherClose"));

    await expect(answered).resolves.toStrictEqual({
      answer: "declined",
      items: [ended(1, "changed"), ended(2, "changed")],
    });

    for (let n = 0; n < NOES_IN_A_ROW; n++) {
      call.mockResolvedValue(together(among(1, { ticket: `again-${n}` }), among(2)));
      yes.mockRejectedValue({ code: "changed" });
      const next = propose(wishes(1, 2));
      await answer(yesButton(2));
      await userEvent.click(await screen.findByRole("button", { name: t("pluginTogetherClose") }));
      await next;
    }
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW + 1);
  });

  it("answers done to a resolution of several files", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1, { does: "takes" }), settled(2)));
    const args = {
      changes: [
        { path: path(1), keep: "file" },
        { path: path(2), keep: "neither" },
      ],
    };
    const answered = proposes(
      plugin(),
      handOf(() => true),
    )[RESOLVE_METHOD].run(args);

    expect(
      await screen.findByRole("dialog", { name: fill("pluginWriteTakesTitle", "Acme") }),
    ).toBeTruthy();
    await answer(yesButton(1));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "done")],
    });
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", RESOLVE_METHOD, args, "token");
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");
  });

  it("closes when the plugin goes away, declines nothing for good and counts no no", async () => {
    render(<PluginAsking />);
    const halt = new AbortController();
    call.mockResolvedValue(together(among(1), among(2)));
    const gone = propose(wishes(1, 2), halt.signal);
    await screen.findByRole("dialog");

    act(() => halt.abort());

    await expect(gone).resolves.toStrictEqual({
      answer: "declined",
      items: [ended(1, "declined"), ended(2, "declined")],
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();

    for (let n = 0; n < NOES_IN_A_ROW; n++) {
      const stop = new AbortController();
      const next = propose(wishes(1, 2), stop.signal);
      await screen.findByRole("dialog");
      act(() => stop.abort());
      await next;
    }
    const again = propose(wishes(1, 2));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer(yesButton(2));
    await expect(again).resolves.toMatchObject({ answer: "done" });
  });

  it("opens the changes from the start while their lines add up to 1,500, and one that does not fit stays closed", async () => {
    render(<PluginAsking />);
    const many = (n: number, word: string) =>
      Array.from({ length: n }, (_, i) => ({ side: "file", text: `${word}-${i}` }));
    call.mockResolvedValue(
      together(
        among(1, { lines: many(1_000, "first") }),
        among(2, { lines: [{ side: "same", text: "kept" }, ...many(600, "second")] }),
        among(3, { lines: many(400, "third") }),
      ),
    );
    const answered = propose(wishes(1, 2, 3));

    const dialog = await screen.findByRole("dialog");

    expect(dialog.textContent).toContain("first-0");
    expect(dialog.textContent).not.toContain("second-0");
    expect(dialog.textContent).toContain("third-0");
    expect(screen.getAllByRole("button", { name: t("pluginTogetherHide") })).toHaveLength(2);
    const closed = screen.getByRole("button", { name: fill("pluginTogetherShow", "600") });
    expect(closed.getAttribute("aria-expanded")).toBe("false");

    await userEvent.click(closed);

    expect(dialog.textContent).toContain("second-0");
    expect(closed.getAttribute("aria-expanded")).toBe("true");
    expect(closed.textContent).toBe(t("pluginTogetherHide"));
    await answer(noButton());
    await answered;
  });

  it("opens every file of a small question in order and starts closed the ones that come after the limit", async () => {
    render(<PluginAsking />);
    const many = (n: number) =>
      Array.from({ length: n }, (_, i) => ({ side: "file", text: `l${i}` }));
    call.mockResolvedValue(
      together(
        among(1, { lines: many(1_500) }),
        among(2, { lines: [{ side: "file", text: "later" }] }),
      ),
    );
    const answered = propose(wishes(1, 2));

    const dialog = await screen.findByRole("dialog");

    expect(dialog.textContent).not.toContain("later");
    expect(screen.getByRole("button", { name: fill("pluginTogetherShow", "1") })).toBeTruthy();
    await answer(noButton());
    await answered;
  });

  it("uses the title for one file when only one is left to ask", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(settled(1), refused(2, "unfit"), among(3, { does: "makes" })));
    const answered = propose(wishes(1, 2, 3));

    expect(
      await screen.findByRole("dialog", { name: fill("pluginWriteMakesTitle", "Acme") }),
    ).toBeTruthy();
    expect(screen.getAllByRole("checkbox")).toHaveLength(1);
    await answer(yesButton(1));

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      items: [ended(1, "done"), ended(2, "unfit"), ended(3, "done")],
    });
  });

  it("waits for every folded change still marked to be opened once", async () => {
    render(<PluginAsking />);
    const long = (n: number) =>
      among(n, { lines: Array.from({ length: 800 }, () => ({ side: "file", text: `of ${n}` })) });
    call.mockResolvedValue(together(long(1), long(2), long(3)));
    const answered = propose(wishes(1, 2, 3));
    await screen.findByRole("dialog");
    await settle();
    const show = () => screen.getAllByRole("button", { name: fill("pluginTogetherShow", "800") });

    expect(show()).toHaveLength(2);
    expect((yesOf(3) as HTMLButtonElement).disabled).toBe(true);
    expect(whyOf(yesOf(3))).toBe(t("pluginTogetherUnseen"));

    await userEvent.click(show()[0]);
    expect((yesOf(3) as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(screen.getAllByRole("checkbox")[2]);
    expect((yesOf(2) as HTMLButtonElement).disabled).toBe(false);
    await userEvent.click(screen.getAllByRole("checkbox")[2]);
    await userEvent.click(show()[0]);
    expect((yesOf(3) as HTMLButtonElement).disabled).toBe(false);
    expect(whyOf(yesOf(3))).toBe(t("pluginTogetherSeen"));

    await userEvent.click(screen.getAllByRole("button", { name: t("pluginTogetherHide") })[2]);
    await userEvent.click(yesOf(3));
    await expect(answered).resolves.toMatchObject({ answer: "done" });
  });

  it("says nothing of folded changes when all of them are open", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(together(among(1), among(2)));
    const answered = propose(wishes(1, 2));
    await screen.findByRole("dialog");
    await settle();

    expect(screen.queryByText(t("pluginTogetherUnseen"))).toBeNull();
    expect(screen.queryByText(t("pluginTogetherSeen"))).toBeNull();
    await userEvent.click(yesOf(2));
    await answered;
  });

  it("answers one change with one item, asked the way a lone file is", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(single(1));
    const answered = propose(wishes(1));

    await answer(t("pluginWriteYes"));

    await expect(answered).resolves.toStrictEqual(alone(1, "done"));
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", PROPOSE_METHOD, wishes(1), "token");
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");

    call.mockResolvedValue({ kind: "settled" });
    await expect(propose(wishes(1))).resolves.toStrictEqual(alone(1, "done"));
    await expect(
      proposes(
        plugin(),
        handOf(() => true),
      )[RESOLVE_METHOD].run({
        changes: [{ path: path(1), keep: "neither" }],
      }),
    ).resolves.toStrictEqual(alone(1, "done"));
  });
});
