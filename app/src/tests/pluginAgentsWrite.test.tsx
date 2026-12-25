import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  pluginAgentsYes: vi.fn(async () => undefined),
  pluginAgentsWrite: vi.fn(),
  callToken: () => "token",
}));

import { pluginAgentsWrite, pluginAgentsYes, pluginCall, pluginLinkedYes } from "../api/plugins";
import { fill, t } from "../locales";
import { type AGENTS_WRITES, writesAgents } from "../plugins/agentsProposing";
import { handOf } from "../plugins/gesture";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const write = vi.mocked(pluginAgentsWrite);
const agentsYes = vi.mocked(pluginAgentsYes);
const linkedYes = vi.mocked(pluginLinkedYes);

type Method = (typeof AGENTS_WRITES)[number];

const AT = "~/.claude/CLAUDE.md";
const OTHER = "~/.codex/AGENTS.md";
const ARGS = { file: "rule-1", here: true };

const file = (over: Record<string, unknown> = {}) => ({
  assistant: "Claude",
  at: AT,
  title: "Voice",
  does: "changes",
  lines: [
    { side: "tisty", text: "old words" },
    { side: "file", text: "new words" },
  ],
  onlyEndings: false,
  endings: false,
  ...over,
});

const looked = (over: Record<string, unknown> = {}) => ({
  kind: "agents",
  ticket: "ticket-1",
  print: "print-1",
  does: "applies",
  title: "Voice",
  to: null,
  loses: [],
  loose: [],
  untouched: [],
  everywhere: false,
  rule: null,
  files: [file()],
  ...over,
});

const plugin = (): OpenPlugin =>
  ({ id: "acme", name: "Acme", granted: ["agents.write"], hears: [] }) as unknown as OpenPlugin;

const ask = (
  method: Method = "agents.setHere",
  {
    args = ARGS as unknown,
    allowed = (() => true) as () => boolean,
    signal = undefined as AbortSignal | undefined,
  } = {},
) => writesAgents(plugin(), handOf(allowed))[method].run(args, signal);

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

const whyOf = (one: Element) =>
  document.getElementById(one.getAttribute("aria-describedby") ?? "")?.textContent;

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

async function answer(word: Parameters<typeof t>[0]) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(button(word));
}

beforeEach(() => {
  call.mockReset();
  write.mockReset();
  write.mockResolvedValue({ id: null, left: [] });
  agentsYes.mockClear();
  linkedYes.mockClear();
  forgetNoes();
});

afterEach(async () => {
  if (screen.queryByRole("dialog")) {
    await settle();
    await userEvent.keyboard("{Escape}");
  }
  cleanup();
});

const LEFT = [
  "pluginAgentsLeftAsks",
  "pluginAgentsLeftGone",
  "pluginAgentsLeftPaused",
  "pluginAgentsLeftEmpty",
  "pluginAgentsLeftShut",
  "pluginAgentsLeftChanged",
] as const;

const METHODS = [
  { method: "agents.setHere", does: "applies", yes: "pluginAgentsAppliesYes", made: false },
  { method: "agents.setHere", does: "quits", yes: "agentSkillLeave", made: false },
  { method: "agents.addLead", does: "leads", yes: "pluginAgentsLeadsYes", made: false },
  { method: "agents.createRule", does: "makes", yes: "pluginAgentsMakesYes", made: true },
  { method: "agents.copyRule", does: "copies", yes: "pluginAgentsCopiesYes", made: true },
  { method: "agents.createSkill", does: "starts", yes: "pluginAgentsStartsYes", made: true },
  { method: "agents.moveSkill", does: "moves", yes: "pluginAgentsMovesYes", made: false },
] as const;

describe("a plugin asks to change what Agents writes", () => {
  it("waits for a change too long to draw at once to be opened", async () => {
    render(<PluginAsking />);
    const lines = Array.from({ length: 1_501 }, (_, n) => ({ side: "file", text: `line ${n}` }));
    call.mockResolvedValue(looked({ files: [file({ lines })] }));
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    const yes = () => button("pluginAgentsAppliesYes") as HTMLButtonElement;

    expect(yes().disabled).toBe(true);
    expect(whyOf(yes())).toBe(t("pluginTogetherUnseen"));
    await userEvent.click(yes());
    expect(write).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: fill("pluginTogetherShow", "1501") }));
    expect(yes().disabled).toBe(false);
    await userEvent.click(yes());
    await answered;
    expect(write).toHaveBeenCalledOnce();
  });

  it("waits for nothing more when the folded file says what the rule above it says", async () => {
    render(<PluginAsking />);
    const lines = Array.from({ length: 1_501 }, (_, n) => ({ side: "file", text: `line ${n}` }));
    call.mockResolvedValue(looked({ rule: file({ lines }), files: [file({ lines })] }));
    const answered = ask();
    await answer("pluginAgentsAppliesYes");
    await answered;
    expect(write).toHaveBeenCalledOnce();
  });

  it("spells what a path or a title hides", async () => {
    render(<PluginAsking />);
    const at = "~/.claude/rules/dm.\u202Eexe";
    call.mockResolvedValue(
      looked({ title: "Vo\u200Bice", loses: ["Co\u200Bdex"], files: [file({ at })] }),
    );
    const answered = ask();
    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginAgentsAppliesTitle", "Acme", "Vo⟨U+200B⟩ice"),
    });
    expect(dialog.textContent).toContain("dm.⟨U+202E⟩exe");
    expect(dialog.textContent).toContain("Co⟨U+200B⟩dex");
    expect(dialog.textContent).not.toMatch(/[\u200B\u202E]/);
    await answer("pluginAgentsAppliesYes");
    await answered;
  });

  it("shows a rule too long to compare whole, once, and waits for the end of every text", async () => {
    const ends: { at: Element; reach: () => void }[] = [];
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        constructor(private readonly tell: (all: unknown[]) => void) {}
        observe(at: Element) {
          ends.push({
            at,
            reach: () => this.tell([{ isIntersecting: true, intersectionRatio: 1 }]),
          });
        }
        disconnect() {}
      },
    );
    const long = { lines: [], cut: true, whole: "Spanish.\nlast line" };
    call.mockResolvedValue(
      looked({
        does: "copies",
        rule: { ...file({ does: "takes", at: "" }), ...long },
        files: [file(long), file({ at: OTHER, ...long, whole: "Other words." })],
      }),
    );
    render(<PluginAsking />);
    const answered = ask("agents.copyRule");

    await screen.findByRole("dialog");
    const texts = screen.getAllByRole("region", { name: t("agentChoiceWhole") });
    expect(texts.map((one) => one.textContent)).toStrictEqual([
      expect.stringContaining("last line"),
      expect.stringContaining("Other words."),
    ]);
    const yes = () => button("pluginAgentsCopiesYes") as HTMLButtonElement;
    await settle();
    expect(yes().disabled).toBe(true);
    const reach = (one: HTMLElement) =>
      act(() => {
        for (const end of ends) if (one.contains(end.at)) end.reach();
      });
    reach(texts[0]);
    expect(yes().disabled).toBe(true);
    reach(texts[1]);
    await userEvent.click(yes());
    await expect(answered).resolves.toMatchObject({ answer: "done" });
    vi.unstubAllGlobals();
  });

  it("offers exactly the six methods, each patient and under agents.write", () => {
    const methods = writesAgents(
      plugin(),
      handOf(() => true),
    );

    expect(Object.keys(methods)).toEqual([
      "agents.setHere",
      "agents.addLead",
      "agents.createRule",
      "agents.copyRule",
      "agents.createSkill",
      "agents.moveSkill",
    ]);
    for (const one of Object.values(methods)) {
      expect(one.permission).toBe("agents.write");
      expect(one.patient).toBe(true);
    }
  });

  it.each(METHODS)(
    "writes $method once on a yes and hands the plugin only how it ended",
    async ({ method, does, yes, made }) => {
      render(<PluginAsking />);
      call.mockResolvedValue(looked({ does }));
      write.mockResolvedValue({ id: "rule-9", left: [] });
      const answered = ask(method);

      await answer(yes);

      await expect(answered).resolves.toStrictEqual(
        made ? { answer: "done", id: "rule-9" } : { answer: "done" },
      );
      expect(call).toHaveBeenCalledExactlyOnceWith("acme", method, ARGS, "token");
      expect(write).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1");
      expect(agentsYes).not.toHaveBeenCalled();
      expect(linkedYes).not.toHaveBeenCalled();
      expect(screen.queryByRole("dialog")).toBeNull();
    },
  );

  it.each(METHODS)(
    "answers a no to $method with declined and writes nothing",
    async ({ method, does, made }) => {
      render(<PluginAsking />);
      call.mockResolvedValue(looked({ does }));
      const answered = ask(method);

      await answer("pluginWriteNo");

      await expect(answered).resolves.toStrictEqual(
        made ? { answer: "declined", id: null } : { answer: "declined" },
      );
      expect(write).not.toHaveBeenCalled();
      expect(agentsYes).not.toHaveBeenCalled();
      expect(linkedYes).not.toHaveBeenCalled();
      expect(screen.queryByRole("dialog")).toBeNull();
    },
  );

  it.each(METHODS)(
    "answers done to $method with no dialog when nothing would change",
    async ({ method, made }) => {
      render(<PluginAsking />);
      call.mockResolvedValue({ kind: "settled" });

      await expect(ask(method)).resolves.toStrictEqual(
        made ? { answer: "done", id: null } : { answer: "done" },
      );

      expect(screen.queryByRole("dialog")).toBeNull();
      expect(write).not.toHaveBeenCalled();
    },
  );
});

const DIALOGS = [
  {
    does: "applies",
    title: () => fill("pluginAgentsAppliesTitle", "Acme", "Voice"),
    means: "pluginAgentsApplies",
    yes: "pluginAgentsAppliesYes",
  },
  {
    does: "leaves",
    title: () => fill("pluginAgentsLeavesTitle", "Acme", "Voice"),
    means: "pluginAgentsLeaves",
    yes: "pluginAgentsLeavesYes",
  },
  {
    does: "leads",
    title: () => fill("pluginAgentsLeadsTitle", "Acme", "Voice"),
    means: "pluginAgentsLeads",
    yes: "pluginAgentsLeadsYes",
  },
  {
    does: "makes",
    title: () => fill("pluginAgentsMakesTitle", "Acme", "Codex"),
    means: "pluginAgentsMakes",
    yes: "pluginAgentsMakesYes",
  },
  {
    does: "copies",
    title: () => fill("pluginAgentsCopiesTitle", "Acme", "Voice"),
    means: "pluginAgentsCopies",
    yes: "pluginAgentsCopiesYes",
  },
  {
    does: "starts",
    title: () => fill("pluginAgentsStartsTitle", "Acme", "Voice"),
    means: "pluginAgentsStarts",
    yes: "pluginAgentsStartsYes",
  },
  {
    does: "moves",
    title: () => fill("pluginAgentsMovesTitle", "Acme", "Voice"),
    means: "pluginAgentsMoves",
    yes: "pluginAgentsMovesYes",
  },
] as const;

describe("the dialog of a change to Agents", () => {
  it("names a change with no title as an untitled document", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ title: null }));
    void ask();

    expect(
      await screen.findByRole("dialog", {
        name: fill("pluginAgentsAppliesTitle", "Acme", t("untitledDoc")),
      }),
    ).toBeTruthy();
  });

  it.each(DIALOGS)(
    "says what $does means, who loses its place and every file",
    async ({ does, title, means, yes }) => {
      render(<PluginAsking />);
      call.mockResolvedValue(
        looked({
          does,
          to: "Codex",
          loses: ["Old voice", "Older voice"],
          files: [
            file({ does: "makes" }),
            file({ assistant: "Codex", at: OTHER }),
            file({ assistant: "Gemini", at: "~/.gemini/GEMINI.md", does: "removes" }),
          ],
        }),
      );
      void ask();

      const dialog = await screen.findByRole("dialog", { name: title() });
      const said = dialog.textContent;
      expect(said).toContain(fill(means, "Codex"));
      expect(said).toContain(t("pluginAgentsLoses"));
      expect(
        within(dialog)
          .getAllByRole("listitem")
          .map((one) => one.textContent),
      ).toEqual(expect.arrayContaining(["Old voice", "Older voice"]));
      expect(said).toContain(fill("pluginAgentsFiles", "3"));
      expect(said).toContain(AT);
      expect(said).toContain(OTHER);
      expect(said).toContain("~/.gemini/GEMINI.md");
      expect(said).toContain(fill("pluginAgentsFileMakes", "Claude"));
      expect(said).toContain(fill("pluginAgentsFileChanges", "Codex"));
      expect(said).toContain(fill("pluginAgentsFileRemoves", "Gemini"));
      expect(said).not.toContain(t("pluginAgentsNoFile"));
      expect(button(yes)).toBeTruthy();
      expect(button("pluginWriteNo")).toBeTruthy();
    },
  );

  it.each(DIALOGS)("says no file changes for $does with no file", async ({ does, yes }) => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does, to: "Codex", files: [] }));
    void ask();

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(t("pluginAgentsNoFile"));
    expect(dialog.textContent).not.toContain(t("pluginAgentsLoses"));
    expect(dialog.textContent).not.toContain(fill("pluginAgentsFiles", "0"));
    expect(button(yes)).toBeTruthy();
  });

  it("says a change reaches the other computers only when it does", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "moves" }));
    const halt = new AbortController();
    const answered = ask("agents.moveSkill", { signal: halt.signal });
    const here = await screen.findByRole("dialog");
    expect(here.textContent).not.toContain(t("pluginAgentsEverywhere"));
    act(() => halt.abort());
    await answered;

    call.mockResolvedValue(looked({ does: "moves", everywhere: true }));
    void ask("agents.moveSkill");

    const everywhere = await screen.findByRole("dialog");
    expect(everywhere.textContent).toContain(t("pluginAgentsEverywhere"));
  });

  it("names the folders a moved skill leaves behind", async () => {
    render(<PluginAsking />);
    const left = ["~/.agents/skills/x", "~/.claude/skills/x"];
    call.mockResolvedValue(looked({ does: "moves", loose: left, files: [] }));
    void ask("agents.moveSkill");

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(t("pluginAgentsLoose"));
    expect(
      within(dialog)
        .getAllByRole("listitem")
        .map((one) => one.textContent),
    ).toEqual(left);
  });

  it.each([
    ["asks", "pluginAgentsLeftAsks"],
    ["gone", "pluginAgentsLeftGone"],
    ["paused", "pluginAgentsLeftPaused"],
    ["empty", "pluginAgentsLeftEmpty"],
    ["shut", "pluginAgentsLeftShut"],
  ] as const)("names the files left as they are, and that it is for %s", async (why, word) => {
    render(<PluginAsking />);
    const kept = ["~/.claude/skills/x/a.py"];
    const untouched = kept.map((at) => ({ at, why }));
    call.mockResolvedValue(looked({ does: "moves", untouched, files: [] }));
    void ask("agents.moveSkill");

    const dialog = await screen.findByRole("dialog");
    expect(LEFT.filter((one) => dialog.textContent?.includes(t(one)))).toEqual([word]);
    expect(dialog.textContent).not.toContain(t("pluginAgentsLoose"));
    expect(
      within(dialog)
        .getAllByRole("listitem")
        .map((one) => one.textContent),
    ).toEqual(kept);
  });

  it("says nothing of folders left behind when there are none", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "moves", files: [] }));
    void ask("agents.moveSkill");

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).not.toContain(t("pluginAgentsLoose"));
    expect(within(dialog).queryAllByRole("listitem")).toEqual([]);
  });

  it("makes a rule for all your agents when it is for no one assistant", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "makes", title: null, files: [] }));
    void ask("agents.createRule");

    expect(
      await screen.findByRole("dialog", {
        name: fill("pluginAgentsMakesTitle", "Acme", t("pluginAgentsAll")),
      }),
    ).toBeTruthy();
  });

  it("copies into the rule for all your agents when it is for no one assistant", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked({ does: "copies" }));
    void ask("agents.copyRule");

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain(fill("pluginAgentsCopies", t("pluginAgentsAll")));
    expect(dialog.textContent).toContain(t("agentCopyAgainNote"));
  });

  it("shows how the rule copied into changes, beside the files", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({
        does: "copies",
        to: "Codex",
        rule: file({
          does: "takes",
          lines: [
            { side: "same", text: "kept in the rule" },
            { side: "file", text: "added to the rule" },
          ],
        }),
        files: [],
      }),
    );
    void ask("agents.copyRule");

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain("kept in the rule");
    expect(dialog.textContent).toContain("added to the rule");
    expect(dialog.textContent).toContain(t("pluginWriteKeptDoc"));
  });

  it("shows once a change that several files share, and names each of them", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({
        does: "starts",
        files: [
          file({ does: "makes" }),
          file({ does: "makes", assistant: "Codex", at: OTHER }),
          file({ assistant: "Gemini", at: "~/.gemini/GEMINI.md" }),
        ],
      }),
    );
    void ask("agents.createSkill");

    const dialog = await screen.findByRole("dialog");
    const [shared, alone, ...more] = within(dialog).getAllByRole("listitem");
    expect(more).toEqual([]);
    expect(shared.textContent).toContain(AT);
    expect(shared.textContent).toContain(fill("pluginAgentsFileMakes", "Claude"));
    expect(shared.textContent).toContain(OTHER);
    expect(shared.textContent).toContain(fill("pluginAgentsFileMakes", "Codex"));
    expect(shared.textContent?.split("new words")).toHaveLength(2);
    expect(alone.textContent).toContain("~/.gemini/GEMINI.md");
    expect(dialog.textContent).toContain(fill("pluginAgentsFiles", "3"));
  });

  it("promises a copy only for a file that was there", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({ files: [file({ does: "makes" }), file({ assistant: "Codex", at: OTHER })] }),
    );
    void ask();

    await screen.findByRole("dialog");
    const [made, changed] = screen.getAllByRole("listitem");
    expect(made.textContent).not.toContain(t("pluginWriteKept"));
    expect(changed.textContent).toContain(t("pluginWriteKept"));
  });

  it("starts closed the file that changes just as the rule does", async () => {
    render(<PluginAsking />);
    const more = file({ assistant: "Codex", at: OTHER, lines: [{ side: "file", text: "more" }] });
    call.mockResolvedValue(
      looked({ does: "copies", to: "Codex", rule: file({ does: "takes" }), files: [file(), more] }),
    );
    void ask("agents.copyRule");

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent?.split("new words")).toHaveLength(2);
    expect(screen.getByRole("button", { name: fill("pluginTogetherShow", "2") })).toBeTruthy();
    expect(screen.getAllByRole("button", { name: t("pluginTogetherHide") })).toHaveLength(1);
  });

  it("hides the change of a file and shows it again", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    void ask();
    const dialog = await screen.findByRole("dialog");
    const hide = screen.getByRole("button", { name: t("pluginTogetherHide") });
    expect(hide.getAttribute("aria-expanded")).toBe("true");
    expect(dialog.textContent).toContain("new words");

    await userEvent.click(hide);

    expect(dialog.textContent).not.toContain("new words");
    const show = screen.getByRole("button", { name: fill("pluginTogetherShow", "2") });
    expect(show.getAttribute("aria-expanded")).toBe("false");

    await userEvent.click(show);

    expect(dialog.textContent).toContain("new words");
  });

  it("starts the changes past 1,500 lines closed, and opens them when asked", async () => {
    const long = (word: string, count: number) =>
      Array.from({ length: count }, (_, n) => ({ side: "file", text: `${word} ${n};` }));
    render(<PluginAsking />);
    call.mockResolvedValue(
      looked({
        files: [
          file({ at: "~/a.md", lines: long("alpha", 1000) }),
          file({ at: "~/b.md", lines: long("beta", 500) }),
          file({ at: "~/c.md", lines: long("gamma", 2) }),
        ],
      }),
    );
    void ask();
    const dialog = await screen.findByRole("dialog");

    expect(screen.getAllByRole("button", { name: t("pluginTogetherHide") })).toHaveLength(2);
    expect(dialog.textContent).toContain("alpha 999;");
    expect(dialog.textContent).toContain("beta 499;");
    expect(dialog.textContent).not.toContain("gamma 0;");

    await userEvent.click(screen.getByRole("button", { name: fill("pluginTogetherShow", "2") }));

    expect(dialog.textContent).toContain("gamma 1;");
  });
});

describe("what the person said to a change of Agents", () => {
  it("does not ask again for the same change once declined", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = ask("agents.createRule");
    await answer("pluginWriteNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    await expect(ask("agents.createRule")).resolves.toStrictEqual({
      answer: "declined",
      id: null,
    });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(write).not.toHaveBeenCalled();
  });

  it("asks no more, not even Rust, after so many noes in a row", async () => {
    render(<PluginAsking />);
    for (let n = 0; n < NOES_IN_A_ROW; n++) {
      call.mockResolvedValue(looked({ print: `print-${n}` }));
      const refused = ask();
      await answer("pluginWriteNo");
      await refused;
    }
    call.mockClear();

    await expect(ask("agents.setHere")).resolves.toStrictEqual({ answer: "declined" });
    await expect(ask("agents.copyRule")).resolves.toStrictEqual({ answer: "declined", id: null });

    expect(call).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(write).not.toHaveBeenCalled();
  });

  it("stays open and says why when the yes fails, and the no after it does not decline that change", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    write.mockRejectedValueOnce({ code: "changed" });
    const answered = ask();
    await answer("pluginAgentsAppliesYes");

    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoChanged"));
    expect(screen.queryByRole("button", { name: t("pluginAgentsAppliesYes") })).toBeNull();
    expect(document.activeElement).toBe(button("close"));
    await userEvent.click(button("close"));
    await expect(answered).resolves.toStrictEqual({ answer: "failed" });

    const again = ask();
    await answer("pluginAgentsAppliesYes");
    await expect(again).resolves.toStrictEqual({ answer: "done" });
  });

  it("lets the person say yes again when only the writing failed", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    write.mockRejectedValueOnce({ code: "notWritten" });
    const answered = ask();
    await answer("pluginAgentsAppliesYes");
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoNotWritten"));

    await userEvent.click(button("pluginAgentsAppliesYes"));

    await expect(answered).resolves.toStrictEqual({ answer: "done" });
    expect(write).toHaveBeenCalledTimes(2);
  });

  it.each([
    { method: "agents.setHere", ended: { answer: "done" } },
    { method: "agents.createRule", ended: { answer: "done", id: "rule-9" } },
  ] as const)(
    "lists the files $method left as they were, and closing still answers done",
    async ({ method, ended }) => {
      render(<PluginAsking />);
      call.mockResolvedValue(looked());
      write.mockResolvedValue({ id: "rule-9", left: [AT, OTHER] });
      const told = vi.fn();
      const answered = ask(method);
      void answered.then(told);
      await answer("pluginAgentsAppliesYes");

      const dialog = await screen.findByRole("dialog", { name: t("pluginTogetherLeft") });
      expect(within(dialog).getByRole("alert").textContent).toBe(t("pluginAgentsLeftWhy"));
      expect(
        within(dialog)
          .getAllByRole("listitem")
          .map((one) => one.textContent),
      ).toEqual([AT, OTHER]);
      expect(told).not.toHaveBeenCalled();

      await userEvent.click(button("pluginTogetherClose"));

      await expect(answered).resolves.toStrictEqual(ended);
      expect(write).toHaveBeenCalledTimes(1);
      expect(screen.queryByRole("dialog")).toBeNull();
    },
  );
});

describe("when a change of Agents may not be asked", () => {
  it.each(METHODS)("refuses $method outside a command before asking Rust", async ({ method }) => {
    await expect(ask(method, { allowed: () => false })).rejects.toMatchObject({ code: "denied" });

    expect(call).not.toHaveBeenCalled();
    expect(write).not.toHaveBeenCalled();
  });

  it("refuses when the command ended while Rust looked, and shows nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const allowed = vi.fn().mockReturnValueOnce(true).mockReturnValue(false);

    await expect(ask("agents.setHere", { allowed })).rejects.toMatchObject({ code: "denied" });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(write).not.toHaveBeenCalled();
  });

  it("answers declined when the plugin goes away, and counts no no", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    for (let n = 0; n < NOES_IN_A_ROW; n++) {
      const leaving = new AbortController();
      const answered = ask("agents.createRule", { signal: leaving.signal });
      await screen.findByRole("dialog");

      act(() => leaving.abort());

      await expect(answered).resolves.toStrictEqual({ answer: "declined", id: null });
      expect(screen.queryByRole("dialog")).toBeNull();
    }

    void ask("agents.createRule");

    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(write).not.toHaveBeenCalled();
  });

  it("is busy while another question of the plugin is open", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = ask("agents.setHere");
    await screen.findByRole("dialog");

    await expect(ask("agents.copyRule")).rejects.toMatchObject({ code: "busy" });

    expect(call).toHaveBeenCalledTimes(1);
    await answer("pluginWriteNo");
    await expect(first).resolves.toStrictEqual({ answer: "declined" });
  });
});

const WORDS = [
  "pluginAgentsAppliesTitle",
  "pluginAgentsLeavesTitle",
  "pluginAgentsLeadsTitle",
  "pluginAgentsMakesTitle",
  "pluginAgentsCopiesTitle",
  "pluginAgentsStartsTitle",
  "pluginAgentsMovesTitle",
  "pluginAgentsApplies",
  "pluginAgentsLeaves",
  "pluginAgentsLeads",
  "pluginAgentsMakes",
  "pluginAgentsCopies",
  "pluginAgentsStarts",
  "pluginAgentsMoves",
  "pluginAgentsQuitsTitle",
  "pluginAgentsQuits",
  "pluginAgentsAppliesYes",
  "pluginAgentsLeavesYes",
  "pluginAgentsLeadsYes",
  "pluginAgentsMakesYes",
  "pluginAgentsCopiesYes",
  "pluginAgentsStartsYes",
  "pluginAgentsMovesYes",
  "pluginAgentsAll",
  "pluginAgentsLoses",
  "pluginAgentsEverywhere",
  "pluginAgentsLoose",
  ...LEFT,
  "pluginAgentsFiles",
  "pluginAgentsNoFile",
  "pluginAgentsFileMakes",
  "pluginAgentsFileChanges",
  "pluginAgentsFileRemoves",
  "pluginAgentsLeftWhy",
];

const spoken = import.meta.glob<Record<string, string>>("@locales/*/app/plugins.json", {
  eager: true,
  import: "default",
});

describe("the words for a change of Agents", () => {
  it.each(["en", "es", "fr"])("are all written in %s", (code) => {
    const words = Object.entries(spoken).find(([path]) => path.includes(`/locales/${code}/`))?.[1];

    expect(words).toBeDefined();
    for (const key of WORDS) {
      expect(words?.[key]?.trim(), key).toBeTruthy();
      expect(words?.[key], key).not.toBe(key);
    }
    expect(Object.keys(words ?? {}).filter((key) => key.startsWith("pluginAgents"))).toHaveLength(
      WORDS.length,
    );
  });
});
