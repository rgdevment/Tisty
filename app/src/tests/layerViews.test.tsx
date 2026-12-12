import { cleanup, render, renderHook, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Page, Task } from "../core";
import type { CommitLine, Merging } from "../gitReading";
import type { AheadStep, Layers, PartLayer, RecordStage, TaskRecord } from "../layered";
import { adopt, fill, perCount, t } from "../locales";
import Detail from "../ui/Detail";
import { Notes } from "../ui/LayerBits";
import LayerHistory, { TaskLog } from "../ui/LayerHistory";
import { aheadOf, Finished, PrSection, StepStages, UpNext } from "../ui/LayerMother";
import { countsOf, LayerFacts, useLayers } from "../ui/LayerPages";
import LayerPr, { Mergeable } from "../ui/LayerPr";
import LayerStep from "../ui/LayerStep";
import { recordStageWord } from "../ui/layerWords";
import { glyph, phrase } from "../ui/trailWords";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answers: {} as Record<string, unknown>,
  picked: null as string | null,
}));

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => path,
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    const answer = ipc.answers[cmd];
    return Promise.resolve(typeof answer === "function" ? answer(args) : (answer ?? null));
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(ipc.picked),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

beforeEach(() => {
  ipc.calls = [];
  ipc.answers = {};
  ipc.picked = null;
});

afterEach(cleanup);

const rec = (
  id: string,
  kind: TaskRecord["kind"],
  stage: RecordStage,
  more: Partial<TaskRecord> = {},
): TaskRecord => ({
  id,
  kind,
  stage,
  title: `title-${id}`,
  at: "2026-08-01T10:00:00Z",
  by: "dev_a",
  ...more,
});

const base = (more: Partial<Task> = {}): Task => ({
  id: "01A",
  title: "ship it",
  status: "open",
  priority: "unset",
  order: "a0",
  layered: true,
  steps: [
    { id: "s1", text: "step one text", done: false, order: "a0" },
    { id: "s2", text: "step two text", done: false, order: "a1" },
    { id: "s3", text: "step three text", done: true, order: "a2" },
    { id: "s4", text: "step four text", done: false, order: "a3" },
    { id: "s5", text: "step five text", done: false, order: "a4" },
  ],
  ...more,
});

const layers: Layers = {
  steps: [
    { id: "s1", stage: "todo", prs: 0, issues: 0, pending: 0, notes: 0 },
    { id: "s2", stage: "doing", prs: 1, issues: 0, pending: 0, notes: 1 },
    { id: "s3", stage: "done", prs: 0, issues: 0, pending: 0, notes: 0 },
    { id: "s4", stage: "said", prs: 0, issues: 0, pending: 0, notes: 0 },
    { id: "s5", stage: "discarded", prs: 0, issues: 0, pending: 0, notes: 0 },
  ],
  upNext: [],
};

const go = vi.fn();

describe("the new chapters of the trail", () => {
  const named = () => undefined;
  // Page.stage is a StepStage and the recorded and restaged chapters carry a RecordStage: the type cannot hold both.
  const pages = [
    { n: 0, at: "2026-08-01T10:00:00Z", by: "d", chapter: "stepdropped", text: "Old", why: "no" },
    { n: 1, at: "2026-08-01T10:00:00Z", by: "d", chapter: "stepundropped", text: "Old" },
    {
      n: 2,
      at: "2026-08-01T10:00:00Z",
      by: "d",
      chapter: "recorded",
      kind: "pr",
      title: "Fix",
      stage: "open",
    },
    {
      n: 3,
      at: "2026-08-01T10:00:00Z",
      by: "d",
      chapter: "recorded",
      kind: "issue",
      title: "Bug",
      stage: "failed",
    },
    { n: 4, at: "2026-08-01T10:00:00Z", by: "d", chapter: "unrecorded", kind: "pr", title: "Fix" },
    {
      n: 5,
      at: "2026-08-01T10:00:00Z",
      by: "d",
      chapter: "restaged",
      kind: "pr",
      title: "Fix",
      stage: "merged",
      changes: [{ field: "stage", from: "open", to: "merged" }],
    },
    { n: 6, at: "2026-08-01T10:00:00Z", by: "d", chapter: "marked", text: "Pay", on: true },
    { n: 7, at: "2026-08-01T10:00:00Z", by: "d", chapter: "marked", text: "Pay", on: false },
  ] as unknown as Page[];

  it("each have a glyph and a phrase", () => {
    for (const page of pages) {
      expect(glyph(page), page.chapter).not.toBe("");
      expect(phrase(page, named), page.chapter).not.toBe("");
    }
  });

  it("say what they are about, with its stage", () => {
    expect(phrase(pages[0] as Page, named)).toContain("Old");
    expect(phrase(pages[0] as Page, named)).toContain("no");
    expect(phrase(pages[5] as Page, named)).toContain("Fix");
    expect(phrase(pages[5] as Page, named)).toContain(t("layerRecordMerged"));
    expect(phrase(pages[6] as Page, named)).not.toBe(phrase(pages[7] as Page, named));
  });

  it("draw a pr and an issue apart, and a mark on and off apart", () => {
    expect(glyph(pages[2] as Page)).not.toBe(glyph(pages[3] as Page));
    expect(glyph(pages[6] as Page)).not.toBe(glyph(pages[7] as Page));
  });
});

describe("StepStages", () => {
  it("draws all five stages of a step and the why of the discarded one", () => {
    const task = base({
      steps: base().steps?.map((one) =>
        one.id === "s5" ? { ...one, dropped: { why: "not needed", at: "x", by: "dev_a" } } : one,
      ),
      volume: { steps_discarded: 1 },
    });
    render(<StepStages task={task} layers={layers} onGo={go} />);

    for (const word of [
      "layerStageTodo",
      "layerStageDoing",
      "layerStageDone",
      "layerStageSaid",
      "layerStageDiscarded",
    ] as const)
      expect(screen.getAllByRole("img", { name: t(word) }).length).toBeGreaterThan(0);
    expect(screen.getByText("not needed")).toBeTruthy();
    expect(screen.getByText(/1 discarded, apart/)).toBeTruthy();
  });

  it("opens the page of a step that has one, and leaves a step without one inert", async () => {
    const onGo = vi.fn();
    render(<StepStages task={base()} layers={layers} onGo={onGo} />);

    expect(screen.queryByRole("button", { name: "step one text" })).toBeNull();
    expect(screen.getByText(t("layerNoPageYet"), { exact: false })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "step two text" }));

    expect(onGo).toHaveBeenCalledWith({ at: "step", step: "s2" });
  });

  it("falls back to the tick when the layers have not come yet", () => {
    render(<StepStages task={base()} onGo={go} />);

    expect(screen.getAllByRole("img", { name: t("layerStageDone") })).toHaveLength(1);
    expect(screen.getAllByRole("img", { name: t("layerStageTodo") })).toHaveLength(4);
  });
});

describe("PrSection", () => {
  const task = base({
    records: [
      rec("merged", "pr", "merged", { url: "https://x.test/o/r/pull/3" }),
      rec("open", "pr", "open", { url: "https://x.test/o/r/pull/2" }),
      rec("failed", "pr", "failed", { url: "https://x.test/o/r/pull/1" }),
      rec("gone", "pr", "discarded"),
    ],
  });

  it("tells a record with no link as a branch, never as open", () => {
    const branches = base({
      records: [
        rec("fresh", "pr", "open", { repo: "o/r", branch: "feat/x" }),
        rec("broken", "pr", "failed", { repo: "o/r", branch: "feat/y" }),
        rec("linked", "pr", "open", { url: "https://x.test/o/r/pull/4" }),
      ],
    });
    render(<PrSection task={branches} onGo={go} />);
    const rows = screen.getAllByRole("listitem").map((one) => one.textContent ?? "");
    const row = (id: string) => rows.find((one) => one.includes(`title-${id}`)) ?? "";

    expect(row("fresh")).toContain(t("layerRecordBranch"));
    expect(row("fresh")).not.toContain(recordStageWord("open"));
    expect(row("broken")).toContain(`${recordStageWord("failed")} · ${t("layerRecordBranch")}`);
    expect(row("linked")).toContain(recordStageWord("open"));
    expect(row("linked")).not.toContain(t("layerRecordBranch"));
  });

  it("puts the failed one first", () => {
    render(<PrSection task={task} onGo={go} />);
    const rows = screen.getAllByRole("listitem").map((one) => one.textContent ?? "");

    expect(rows[0]).toContain("title-failed");
    expect(rows[1]).toContain("title-open");
    expect(rows[2]).toContain("title-merged");
    expect(rows[3]).toContain("title-gone");
  });

  it("counts as open what is not merged or discarded, and leaves a discarded branch out", () => {
    render(<PrSection task={task} onGo={go} />);

    expect(screen.getByText(perCount("layerOpenOf", 2, { other: "3" }))).toBeTruthy();
  });

  it("says nothing is open when its only records are branches that have ended", () => {
    const ended = base({ records: [rec("branch", "pr", "merged", { branch: "feat/x" })] });
    render(<PrSection task={ended} onGo={go} />);

    expect(screen.getByText(perCount("layerOpenOf", 0, { other: "1" }))).toBeTruthy();
    expect(screen.queryByText(perCount("leftOpenBranches", 1), { exact: false })).toBeNull();
  });

  it("says an open branch apart from the pull requests instead of counting it as one", () => {
    const mixed = base({
      records: [
        rec("branch", "pr", "open", { branch: "feat/x" }),
        rec("merged", "pr", "merged", { url: "https://x.test/o/r/pull/12" }),
      ],
    });
    render(<PrSection task={mixed} onGo={go} />);

    expect(
      screen.getByText(
        `${perCount("layerOpenOf", 0, { other: "1" })} · ${perCount("leftOpenBranches", 1)}`,
      ),
    ).toBeTruthy();
    expect(
      screen.queryByText(perCount("layerOpenOf", 1, { other: "2" }), { exact: false }),
    ).toBeNull();
  });

  it("says only the branches while none has a pull request yet", () => {
    const only = base({ records: [rec("branch", "pr", "open", { branch: "feat/x" })] });
    render(<PrSection task={only} onGo={go} />);

    expect(screen.getByText(perCount("leftOpenBranches", 1))).toBeTruthy();
    expect(
      screen.queryByText(perCount("layerOpenOf", 0, { other: "0" }), { exact: false }),
    ).toBeNull();
  });

  it("puts the open count in the form the language gives that amount", () => {
    const two = base({
      records: [
        rec("open", "pr", "open", { url: "https://x.test/o/r/pull/2" }),
        rec("merged", "pr", "merged", { url: "https://x.test/o/r/pull/3" }),
      ],
    });
    try {
      for (const [tongue, said] of [
        ["en", "1 open of 2"],
        ["es", "1 abierto de 2"],
        ["fr", "1 ouverte sur 2"],
      ]) {
        adopt(tongue);
        render(<PrSection task={two} onGo={go} />);
        expect(screen.getByText(said)).toBeTruthy();
        cleanup();
      }
      adopt("es");
      render(<PrSection task={task} onGo={go} />);
      expect(screen.getByText("2 abiertos de 3", { exact: false })).toBeTruthy();
    } finally {
      adopt("en");
    }
  });

  it("tells a step's open branches apart from its open pull requests", () => {
    const step = {
      id: "s2",
      stage: "doing",
      prs: 1,
      branches: 2,
      issues: 0,
      pending: 0,
      notes: 0,
    } as const;

    expect(countsOf(step)).toBe(
      `${perCount("layerOpenPrs", 1)} · ${perCount("leftOpenBranches", 2)}`,
    );
  });

  it("leaves a branch out of the pull requests it carries", () => {
    const mixed = base({
      records: [
        rec("branch", "pr", "open", { branch: "feat/x" }),
        rec("merged", "pr", "merged", { url: "https://x.test/o/r/pull/12" }),
      ],
    });
    render(<LayerFacts task={mixed} />);

    const card = screen.getByText(perCount("layerFactPrs", 0)).parentElement;
    expect(card?.querySelector("dt")?.textContent).toBe("1");
  });

  it("opens the record's page from its number", async () => {
    const onGo = vi.fn();
    render(<PrSection task={task} onGo={onGo} />);
    await userEvent.click(screen.getByRole("button", { name: /^#1/ }));

    expect(onGo).toHaveBeenCalledWith({ at: "pr", record: "failed" });
  });

  it("opens the record's page from its title too, as one button with the number", async () => {
    const onGo = vi.fn();
    render(<PrSection task={task} onGo={onGo} />);
    await userEvent.click(screen.getByText("title-failed"));

    expect(onGo).toHaveBeenCalledWith({ at: "pr", record: "failed" });
    expect(screen.getAllByRole("button", { name: /^#1title-failed$/ })).toHaveLength(1);
  });

  it("leaves no dot after the title of a pull request with no step", () => {
    const loose = base({
      records: [rec("loose", "pr", "open", { url: "https://x.test/o/r/pull/8" })],
    });
    render(<PrSection task={loose} onGo={go} />);
    const row = screen.getByRole("listitem");

    expect(row.textContent).toContain("title-loose");
    expect(row.textContent).not.toContain("·");
    expect(within(row).queryByRole("button", { name: /\d/ })).toBeTruthy();
  });

  it("shows the step after the title of a pull request that has one", () => {
    const placed = base({
      records: [rec("placed", "pr", "open", { step: "s2", url: "https://x.test/o/r/pull/9" })],
    });
    render(<PrSection task={placed} onGo={go} />);
    const row = screen.getByRole("listitem");

    expect(row.textContent).toContain(`title-placed · ${fill("layerStepN", "2")}`);
  });

  it("draws nothing without pull requests", () => {
    const { container } = render(<PrSection task={base()} onGo={go} />);

    expect(container.textContent).toBe("");
  });

  it("lists the pull requests only linked in the notes with no stage and counts them", () => {
    const linked = [
      { url: "https://x.test/o/r/pull/9", repo: "x.test/o/r", number: 9 },
      { url: "https://x.test/o/r/pull/12", repo: "x.test/o/r", number: 12 },
    ];
    render(<PrSection task={base()} layers={{ steps: [], linked }} onGo={go} />);

    expect(screen.getByText(perCount("layerLinkedOnly", 2))).toBeTruthy();
    expect(screen.queryByText(t("layerLinkedPrs"))).toBeNull();
    expect(screen.getByRole("button", { name: "#9" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "#12" })).toBeTruthy();
    expect(screen.getAllByText(t("layerLinkedNoStage"))).toHaveLength(2);
  });

  it("opens a linked pull request's address from its number", async () => {
    const linked = [{ url: "https://x.test/o/r/pull/9", repo: "x.test/o/r", number: 9 }];
    render(<PrSection task={base()} layers={{ steps: [], linked }} onGo={go} />);
    await userEvent.click(screen.getByRole("button", { name: "#9" }));

    expect(ipc.calls).toContainEqual({
      cmd: "open_link",
      args: { url: "https://x.test/o/r/pull/9" },
    });
  });

  it("still lists the linked pull requests of a closed task that shows only its parts", () => {
    const linked = [
      { url: "https://x.test/o/r/pull/9", repo: "x.test/o/r", number: 9 },
      { url: "https://x.test/o/r/pull/12", repo: "x.test/o/r", number: 12 },
    ];
    render(<PrSection task={task} layers={{ steps: [], linked }} onGo={go} partsOnly />);

    expect(screen.getByText(perCount("layerLinkedOnly", 2))).toBeTruthy();
    expect(screen.getByRole("button", { name: "#9" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "#12" })).toBeTruthy();
    expect(screen.getAllByText(t("layerLinkedNoStage"))).toHaveLength(2);
    expect(screen.queryByText(/^title-failed/)).toBeNull();
  });

  it("draws nothing for a parts-only view with no linked and no part pull requests", () => {
    const { container } = render(
      <PrSection task={task} layers={{ steps: [], linked: [] }} onGo={go} partsOnly />,
    );

    expect(container.textContent).toBe("");
  });

  it("puts the linked ones under their own heading when there are recorded ones too", () => {
    const linked = [{ url: "https://x.test/o/r/pull/9", repo: "x.test/o/r", number: 9 }];
    render(<PrSection task={task} layers={{ steps: [], linked }} onGo={go} />);

    expect(screen.getByText(perCount("layerOpenOf", 2, { other: "3" }))).toBeTruthy();
    expect(screen.getByText(t("layerLinkedPrs"))).toBeTruthy();
    expect(screen.getByRole("button", { name: "#9" })).toBeTruthy();
    expect(screen.getByText(/^title-failed/)).toBeTruthy();
  });
});

describe("LayerStep", () => {
  const bare = () => render(<LayerStep task={base()} layers={layers} step="s1" onGo={go} />);

  it("shows only the sections that have content", () => {
    bare();

    expect(screen.getByRole("heading", { name: "step one text" })).toBeTruthy();
    for (const word of [
      "layerLog",
      "layerPrs",
      "layerPending",
      "layerIssues",
      "layerDiscarded",
      "layerReferences",
    ] as const)
      expect(screen.queryByText(t(word))).toBeNull();
  });

  it("shows the sections that have content and no others", () => {
    const task = base({
      log: [{ id: "n1", at: "2026-08-01T10:00:00Z", body: "a note on it", step: "s2" }],
      records: [
        rec("p", "pr", "open", { step: "s2" }),
        rec("i", "issue", "open", { step: "s2" }),
        rec("w", "pending", "open", { step: "s2" }),
        rec("d", "pending", "discarded", { step: "s2", why: "moot" }),
      ],
    });
    render(<LayerStep task={task} layers={layers} step="s2" onGo={go} />);

    for (const word of [
      "layerLog",
      "layerPrs",
      "layerPending",
      "layerIssues",
      "layerDiscarded",
    ] as const)
      expect(screen.getByText(t(word)), word).toBeTruthy();
    expect(screen.queryByText(t("layerReferences"))).toBeNull();
    expect(screen.getByText("a note on it")).toBeTruthy();
    expect(screen.getByText("moot")).toBeTruthy();
  });

  it("asks to confirm a step an agent said, and answers through onStepsSaid", async () => {
    const said = vi.fn();
    const task = base({
      steps: base().steps?.map((one) => (one.id === "s4" ? { ...one, said: true } : one)),
    });
    render(<LayerStep task={task} layers={layers} step="s4" onGo={go} onStepsSaid={said} />);

    await userEvent.click(screen.getByRole("button", { name: t("layerConfirm") }));
    expect(said).toHaveBeenLastCalledWith(true, ["s4"]);
    await userEvent.click(screen.getByRole("button", { name: t("stepsSaidLeave") }));
    expect(said).toHaveBeenLastCalledWith(false, ["s4"]);
  });

  it("does not ask to confirm once the task is closed", () => {
    const task = base({ status: "done" });
    render(<LayerStep task={task} layers={layers} step="s4" onGo={go} onStepsSaid={vi.fn()} />);

    expect(screen.queryByRole("button", { name: t("layerConfirm") })).toBeNull();
  });

  it("says why a step was discarded", () => {
    const task = base({
      steps: base().steps?.map((one) =>
        one.id === "s5"
          ? { ...one, dropped: { why: "plans changed", at: "2026-08-01T10:00:00Z", by: "me" } }
          : one,
      ),
    });
    render(<LayerStep task={task} layers={layers} step="s5" onGo={go} />);

    expect(screen.getByText("plans changed")).toBeTruthy();
  });

  it("draws nothing for a step that is not in the task", () => {
    const { container } = render(<LayerStep task={base()} step="nope" onGo={go} />);

    expect(container.textContent).toBe("");
  });
});

describe("LayerPr", () => {
  const withRepo = (more: Partial<TaskRecord> = {}) =>
    base({
      records: [
        rec("r", "pr", "open", {
          step: "s2",
          url: "https://x.test/o/r/pull/7",
          repo: "o/r",
          branch: "feat/x",
          ...more,
        }),
      ],
    });
  const line = {
    tip: "branch",
    branch: "feat/x",
    commit: "abcdef1234567",
    base: "main",
    count: 2,
    behindBase: null,
    mergedBy: null,
    upstream: null,
    commits: [
      {
        hash: "1111111aaaa",
        subject: "first commit subject",
        body: "",
        author: "Ana",
        at: "2026-08-01T10:00:00Z",
        files: [],
        moreFiles: 0,
      },
      {
        hash: "2222222bbbb",
        subject: "second commit subject",
        body: "",
        author: "Ana",
        at: "2026-08-01T11:00:00Z",
        files: [],
        moreFiles: 0,
      },
    ],
  };

  it("lists the commits it reads from git", async () => {
    ipc.answers.pr_commits = { found: "read", folder: "/work/r", line };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    expect(await screen.findByText(/first commit subject/)).toBeTruthy();
    expect(screen.getByText(/second commit subject/)).toBeTruthy();
    expect(ipc.calls.find((one) => one.cmd === "pr_commits")?.args).toEqual({
      repo: "o/r",
      branch: "feat/x",
      commit: null,
    });
  });

  it("offers to choose the folder when this computer has none, and keeps it", async () => {
    ipc.answers.pr_commits = { found: "noFolder" };
    ipc.answers.repo_choose = { chosen: "kept", folder: "/work/r" };
    ipc.picked = "/work/r";
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    await userEvent.click(await screen.findByRole("button", { name: t("layerGitChoose") }));

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "repo_choose")).toBe(true));
    expect(ipc.calls.find((one) => one.cmd === "repo_choose")?.args).toEqual({
      repo: "o/r",
      folder: "/work/r",
    });
    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "pr_commits")).toHaveLength(2),
    );
  });

  it("says another origin was not kept", async () => {
    ipc.answers.pr_commits = { found: "noFolder" };
    ipc.answers.repo_choose = { chosen: "other", origin: "git@x.test:a/b.git" };
    ipc.picked = "/work/other";
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    await userEvent.click(await screen.findByRole("button", { name: t("layerGitChoose") }));

    expect(await screen.findByText(/git@x\.test:a\/b\.git/)).toBeTruthy();
  });

  it("says the branch is missing, with only the record left", async () => {
    ipc.answers.pr_commits = { found: "missing", folder: "/work/r" };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    expect(await screen.findByText(fill("layerGitMissing", "feat/x"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("layerGitChoose") })).toBeNull();
  });

  it("says the commit is missing when the record has no branch", async () => {
    ipc.answers.pr_commits = { found: "missing", folder: "/work/r" };
    render(
      <LayerPr
        task={withRepo({ branch: undefined, commit: "abc1234ffff" })}
        record="r"
        onGo={go}
      />,
    );

    expect(await screen.findByText(t("layerGitCommitMissing"))).toBeTruthy();
  });

  it("says this computer has no git, with no commits and nothing to try again", async () => {
    ipc.answers.pr_commits = { found: "noGit", folder: "/work/r" };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    expect(await screen.findByText(fill("layerGitNoGit", "o/r"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("layerGitAgain") })).toBeNull();
    expect(screen.queryByRole("listitem", { name: /abc/ })).toBeNull();
  });

  it("says macOS keeps Tisty from the folder, and opens its settings page or tries again", async () => {
    ipc.answers.pr_commits = { found: "denied", folder: "/Users/a/Documents/r" };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    expect(await screen.findByText(fill("layerGitDenied", "/Users/a/Documents/r"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("layerGitOpenSettings") }));
    await waitFor(() =>
      expect(ipc.calls.some((one) => one.cmd === "open_files_settings")).toBe(true),
    );

    await userEvent.click(screen.getByRole("button", { name: t("layerGitAgain") }));
    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "pr_commits")).toHaveLength(2),
    );
  });

  it("shows the command that lets git read a folder owned by another user", async () => {
    const allow = "git config --global --add safe.directory /Volumes/Disk/r";
    ipc.answers.pr_commits = { found: "otherOwner", folder: "/Volumes/Disk/r", allow };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    expect(await screen.findByText(fill("layerGitOtherOwner", "/Volumes/Disk/r"))).toBeTruthy();
    expect(screen.getByText(allow)).toBeTruthy();
    expect(screen.getByRole("button", { name: t("layerGitAgain") })).toBeTruthy();
  });

  it("says a chosen folder macOS keeps from Tisty was not kept", async () => {
    ipc.answers.pr_commits = { found: "noFolder" };
    ipc.answers.repo_choose = { chosen: "denied" };
    ipc.picked = "/Users/a/Documents/r";
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    await userEvent.click(await screen.findByRole("button", { name: t("layerGitChoose") }));

    expect(await screen.findByText(t("layerGitChosenDenied"))).toBeTruthy();
  });

  it("offers to try again when git did not answer", async () => {
    ipc.answers.pr_commits = { found: "unread", folder: "/work/r" };
    render(<LayerPr task={withRepo()} record="r" onGo={go} />);

    await userEvent.click(await screen.findByRole("button", { name: t("layerGitAgain") }));

    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "pr_commits")).toHaveLength(2),
    );
  });

  it("does not read git for a record without branch or commit", async () => {
    render(
      <LayerPr task={withRepo({ branch: undefined, commit: undefined })} record="r" onGo={go} />,
    );

    expect(screen.getByRole("heading").textContent).toContain("#7");
    expect(screen.queryByText(t("layerCommits"))).toBeNull();
    await new Promise((done) => setTimeout(done, 20));
    expect(ipc.calls.some((one) => one.cmd === "pr_commits")).toBe(false);
  });

  it("does not read git for a record with neither a repo nor a link that names one", async () => {
    render(<LayerPr task={withRepo({ repo: undefined, url: undefined })} record="r" onGo={go} />);

    expect(screen.queryByText(t("layerCommits"))).toBeNull();
    await new Promise((done) => setTimeout(done, 20));
    expect(ipc.calls.some((one) => one.cmd === "pr_commits")).toBe(false);
  });
});

describe("the history", () => {
  const at = "2026-08-01T10:00:00Z";
  const story: Page[] = [
    { n: 0, at, by: "d", chapter: "planned", text: "alpha-plan", step: "s1" },
    { n: 1, at, by: "d", chapter: "planned", text: "beta-plan", step: "s2" },
    { n: 2, at, by: "d", chapter: "retitled", from: "a", to: "gamma-title" },
  ];
  const lists = [] as never[];

  beforeEach(() => {
    ipc.answers.task_story = { id: "01A", pages: story };
  });

  it("shows the whole task by default", async () => {
    render(<LayerHistory task={base()} lists={lists} onGo={go} />);

    expect(await screen.findByText(/alpha-plan/)).toBeTruthy();
    expect(screen.getByText(/beta-plan/)).toBeTruthy();
    expect(screen.getByText(/gamma-title/)).toBeTruthy();
  });

  it("keeps the pages of one step when a step is chosen", async () => {
    render(<LayerHistory task={base()} lists={lists} step="s2" onGo={go} />);

    expect(await screen.findByText(/beta-plan/)).toBeTruthy();
    expect(screen.queryByText(/alpha-plan/)).toBeNull();
    expect(screen.queryByText(/gamma-title/)).toBeNull();
  });

  it("keeps only the pages of no step with «only the task»", async () => {
    render(<LayerHistory task={base()} lists={lists} step="task" onGo={go} />);

    expect(await screen.findByText(/gamma-title/)).toBeTruthy();
    expect(screen.queryByText(/alpha-plan/)).toBeNull();
    expect(screen.queryByText(/beta-plan/)).toBeNull();
  });

  it("says nothing was found for a step with no pages", async () => {
    render(<LayerHistory task={base()} lists={lists} step="s3" onGo={go} />);

    expect(await screen.findByText(t("layerHistoryEmpty"))).toBeTruthy();
  });

  it("keeps the time of a page on one line", async () => {
    render(<LayerHistory task={base()} lists={lists} onGo={go} />);
    await screen.findByText(/alpha-plan/);

    for (const time of document.querySelectorAll("time")) {
      expect(time.className).toContain("whitespace-nowrap");
    }
    expect(document.querySelectorAll("time")).toHaveLength(3);
  });

  it("goes to the step chosen in the select", async () => {
    const onGo = vi.fn();
    render(<LayerHistory task={base()} lists={lists} onGo={onGo} />);
    await screen.findByText(/alpha-plan/);
    await userEvent.selectOptions(screen.getByLabelText(t("layerShow")), "s2");

    expect(onGo).toHaveBeenLastCalledWith({ at: "history", step: "s2" });
    await userEvent.selectOptions(screen.getByLabelText(t("layerShow")), "task");
    expect(onGo).toHaveBeenLastCalledWith({ at: "history", step: "task" });
    await userEvent.selectOptions(screen.getByLabelText(t("layerShow")), "");
    expect(onGo).toHaveBeenLastCalledWith({ at: "history", step: undefined });
  });

  it("offers the whole task, the task alone and each step", async () => {
    render(<LayerHistory task={base()} lists={lists} onGo={go} />);
    await screen.findByText(/alpha-plan/);
    const options = within(screen.getByLabelText(t("layerShow"))).getAllByRole("option");

    expect(options).toHaveLength(2 + 5);
  });
});

describe("the task log", () => {
  it("lists only the notes that belong to no step", () => {
    const task = base({
      log: [
        { id: "1", at: "2026-08-01T10:00:00Z", body: "for the task" },
        { id: "2", at: "2026-08-01T10:00:00Z", body: "for a step", step: "s1" },
      ],
    });
    render(<TaskLog task={task} onGo={go} />);

    expect(screen.getByText("for the task")).toBeTruthy();
    expect(screen.queryByText("for a step")).toBeNull();
  });

  it("says it is empty", () => {
    render(<TaskLog task={base()} onGo={go} />);

    expect(screen.getByText(t("layerTaskLogEmpty"))).toBeTruthy();
  });
});

describe("Finished", () => {
  const task = base({
    status: "done",
    steps: base().steps?.map((one) =>
      one.id === "s5" ? { ...one, dropped: { why: "overtaken", at: "x", by: "dev_a" } } : one,
    ),
    records: [
      rec("p1", "pr", "merged", { url: "https://x.test/o/r/pull/9" }),
      rec("p2", "pr", "discarded"),
      rec("i1", "issue", "solved", { why: "fixed upstream" }),
      rec("i2", "issue", "open", { why: "still bites" }),
    ],
  });

  it("lists the prs, the solved and open issues and the discarded steps with why", async () => {
    render(<Finished task={task} onGo={go} />);

    expect(await screen.findByText(/title-p1/)).toBeTruthy();
    expect(screen.queryByText(/title-p2/)).toBeNull();
    expect(screen.getByText(/1 discarded PR stays/)).toBeTruthy();
    expect(screen.getByText(t("layerIssuesSolved"))).toBeTruthy();
    expect(screen.getByText(/title-i1/)).toBeTruthy();
    expect(screen.getByText("fixed upstream")).toBeTruthy();
    expect(screen.getByText(t("layerIssuesOpen"))).toBeTruthy();
    expect(screen.getByText(/title-i2/)).toBeTruthy();
    expect(screen.getByText("still bites")).toBeTruthy();
    expect(screen.getByText(t("layerStepsDiscarded"))).toBeTruthy();
    expect(screen.getByText("step five text")).toBeTruthy();
    expect(screen.getByText("overtaken")).toBeTruthy();
  });

  it("leaves out the groups it has nothing for", async () => {
    render(<Finished task={base({ status: "done", records: [] })} onGo={go} />);
    await screen.findByText(t("layerFinished"));

    expect(screen.queryByText(t("layerIssuesSolved"))).toBeNull();
    expect(screen.queryByText(t("layerIssuesOpen"))).toBeNull();
    expect(screen.queryByText(t("layerStepsDiscarded"))).toBeNull();
  });
});

describe("Detail", () => {
  const shown = (task: Task) =>
    render(
      <Detail
        task={task}
        lists={[]}
        known={[]}
        onCollapse={vi.fn()}
        onPatch={vi.fn()}
        onComplete={vi.fn()}
        onDiscard={vi.fn()}
        onReopen={vi.fn()}
        onStillOpen={vi.fn()}
        onErase={vi.fn()}
        onFold={vi.fn()}
        onReadAs={vi.fn()}
        onClose={vi.fn()}
      />,
    );

  it("draws a task that is not layered as before, with no pages nav and no layers asked", async () => {
    ipc.answers.task_story = { id: "01A", pages: [] };
    shown({ ...base(), layered: false });
    await screen
      .findByText("ship it", { selector: "h1, h2, [role=heading], textarea, input" })
      .catch(() => undefined);
    await new Promise((done) => setTimeout(done, 30));

    expect(screen.queryByText(t("layerPages"))).toBeNull();
    expect(screen.queryByText(t("layerTheTask"))).toBeNull();
    expect(screen.queryByText(t("carries"))).toBeNull();
    expect(ipc.calls.some((one) => one.cmd === "task_layers")).toBe(false);
    expect(ipc.calls.some((one) => one.cmd === "task_story")).toBe(true);
  });

  it("draws the pages nav and asks for the layers when the task is layered", async () => {
    ipc.answers.task_layers = layers;
    shown(base());

    expect(await screen.findByText(t("layerPages"))).toBeTruthy();
    expect(screen.getByText(t("layerTheTask"))).toBeTruthy();
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "task_layers")).toBe(true));
  });
});

describe("Mergeable", () => {
  const lineOf = (merging: Merging | null | undefined, base = "origin/main"): CommitLine => ({
    tip: "branch",
    branch: "feat/x",
    commit: "abcdef1234567",
    base,
    count: 2,
    behindBase: null,
    mergedBy: null,
    upstream: null,
    merging,
    commits: [],
  });

  it("says a branch can be merged into the base, naming it without origin/", () => {
    render(<Mergeable line={lineOf({ fit: "clean", ahead: 2, lines: null })} />);

    expect(screen.getByText("Can be merged into main")).toBeTruthy();
    expect(screen.getByText("2 commits not in main")).toBeTruthy();
  });

  it("says a branch has conflicts", () => {
    render(<Mergeable line={lineOf({ fit: "conflicts", ahead: 1, lines: null })} />);

    expect(screen.getByText("Has conflicts with main")).toBeTruthy();
    expect(screen.getByText("1 commit not in main")).toBeTruthy();
  });

  it("says a branch is already in the base and leaves the commit count out", () => {
    render(<Mergeable line={lineOf({ fit: "alreadyIn", ahead: 3, lines: null })} />);

    expect(screen.getByText("Already in main")).toBeTruthy();
    expect(screen.queryByText(/not in main/)).toBeNull();
  });

  it("says when it could not be worked out, with no counts at all", () => {
    const { container } = render(
      <Mergeable line={lineOf({ fit: "unknown", ahead: null, lines: null })} />,
    );

    expect(screen.getByText("Could not be worked out")).toBeTruthy();
    expect(container.querySelectorAll("span")).toHaveLength(1);
  });

  it("says how many of the new lines are already in the base", () => {
    render(
      <Mergeable
        line={lineOf({ fit: "clean", ahead: 1, lines: { new: 10, inBase: 4 } }, "main")}
      />,
    );

    expect(screen.getByText(/1 commit not in main/)).toBeTruthy();
    expect(screen.getByText(/4 of its 10 new lines are already in the base/)).toBeTruthy();
  });

  it("leaves the lines out when the branch added none", () => {
    render(<Mergeable line={lineOf({ fit: "clean", ahead: 1, lines: { new: 0, inBase: 0 } })} />);

    expect(screen.queryByText(/new lines/)).toBeNull();
  });

  it("draws nothing when git said nothing about merging", () => {
    const { container } = render(<Mergeable line={lineOf(undefined)} />);
    const again = render(<Mergeable line={lineOf(null)} />);

    expect(container.textContent).toBe("");
    expect(again.container.textContent).toBe("");
  });

  it("shows up in the page of a pull request that reads from git", async () => {
    ipc.answers.pr_commits = {
      found: "read",
      folder: "/work/r",
      line: lineOf({ fit: "clean", ahead: 2, lines: null }),
    };
    const task = base({
      records: [rec("r", "pr", "open", { repo: "o/r", branch: "feat/x" })],
    });
    render(<LayerPr task={task} record="r" onGo={go} />);

    expect(await screen.findByText("Can be merged into main")).toBeTruthy();
  });
});

describe("useLayers", () => {
  it("never hands the layers of one task to another while the new ones are coming", async () => {
    let release: (one: Layers) => void = () => {};
    ipc.answers.task_layers = (args: { id: string }) =>
      args.id === "01A"
        ? layers
        : new Promise<Layers>((done) => {
            release = done;
          });
    const { result, rerender } = renderHook(({ task }) => useLayers(task), {
      initialProps: { task: base() },
    });
    await waitFor(() => expect(result.current).toEqual(layers));

    rerender({ task: base({ id: "01B" }) });
    await new Promise((done) => setTimeout(done, 20));

    expect(result.current).toBeUndefined();
    const other: Layers = { steps: [], upNext: [], closedWith: "other" };
    release(other);
    await waitFor(() => expect(result.current).toEqual(other));
  });

  it("asks again when a step is marked or unmarked", async () => {
    ipc.answers.task_layers = layers;
    const { rerender } = renderHook(({ task }) => useLayers(task), {
      initialProps: { task: base() },
    });
    const asked = () => ipc.calls.filter((one) => one.cmd === "task_layers").length;
    await waitFor(() => expect(asked()).toBe(1));

    const marks = { s2: { at: "2026-08-01T10:00:00Z", by: "dev_a" } };
    rerender({ task: base({ marks }) });
    await waitFor(() => expect(asked()).toBe(2));

    rerender({ task: base() });
    await waitFor(() => expect(asked()).toBe(3));
  });

  it("asks nothing for a task that is not layered", async () => {
    renderHook(() => useLayers(base({ layered: false })));
    await new Promise((done) => setTimeout(done, 20));

    expect(ipc.calls.some((one) => one.cmd === "task_layers")).toBe(false);
  });
});

describe("a step's page that cannot be read", () => {
  it("does not call onError and still draws the step", async () => {
    ipc.answers.doc_read = () => Promise.reject(new Error("gone"));
    const onError = vi.fn();
    const withPage: Layers = {
      steps: layers.steps.map((one) =>
        one.id === "s2" ? { ...one, page: { id: "p", file: "d-0001" } } : one,
      ),
      upNext: [],
    };
    render(<LayerStep task={base()} layers={withPage} step="s2" onGo={go} onError={onError} />);
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "doc_read")).toBe(true));
    await new Promise((done) => setTimeout(done, 20));

    expect(onError).not.toHaveBeenCalled();
    expect(screen.getByRole("heading", { name: "step two text" })).toBeTruthy();
  });
});

describe("Finished, the closing words", () => {
  const closed = (more: Partial<Task> = {}) => base({ status: "done", records: [], ...more });

  it("tells what the task page says under its closing heading when the agent said nothing", async () => {
    render(
      <Finished
        task={closed()}
        layers={{ steps: [], upNext: [], closedWith: "It worked well." }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(/It worked well\./)).toBeTruthy();
    expect(screen.getByText(t("layerDelivered"))).toBeTruthy();
  });

  it("prefers the agent's own word, as the core tells it, over the page", async () => {
    const task = closed({
      resolved: { entry: "n1" } as Task["resolved"],
      log: [{ id: "n1", at: "2026-08-01T10:00:00Z", body: "Agent summary." }],
    });
    const finished = {
      dropped: false,
      word: "Agent summary.",
      unticked: [],
      openPrs: 0,
      openBranches: 0,
      openIssues: 0,
    };
    render(
      <Finished
        task={task}
        layers={{ steps: [], closedWith: "From the page.", finished }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(/Agent summary\./)).toBeTruthy();
    expect(screen.queryByText(/From the page\./)).toBeNull();
  });

  it("tells nothing delivered when neither has words", async () => {
    render(<Finished task={closed()} layers={{ steps: [], upNext: [] }} onGo={go} />);
    await screen.findByText(t("layerFinished"));

    expect(screen.queryByText(t("layerDelivered"))).toBeNull();
  });
});

describe("LayerPr, a repository read from the link", () => {
  it("reads git with the repo the pull request's link names when the record has none", async () => {
    ipc.answers.pr_commits = { found: "noFolder" };
    const task = base({
      records: [rec("r", "pr", "open", { url: "https://github.com/o/r/pull/7", branch: "feat/x" })],
    });
    render(<LayerPr task={task} record="r" onGo={go} />);

    await waitFor(() =>
      expect(ipc.calls.find((one) => one.cmd === "pr_commits")?.args).toEqual({
        repo: "github.com/o/r",
        branch: "feat/x",
        commit: null,
      }),
    );
  });
});

describe("Notes, a note replaced by a later one", () => {
  const at = "2026-08-01T10:00:00Z";
  const notes = [
    { id: "old", at, body: "first words" },
    { id: "new", at, body: "better words", replaces: "old" },
  ];

  it("is dimmed and says it was replaced, and the later one is not", () => {
    render(<Notes notes={notes} />);
    const [old, later] = screen.getAllByRole("listitem");

    expect(old?.className).toContain("opacity-60");
    expect(old?.textContent).toContain(t("historyReplaced"));
    expect(later?.className).not.toContain("opacity-60");
    expect(later?.textContent).not.toContain(t("historyReplaced"));
    expect(screen.getAllByText(t("historyReplaced"), { exact: false })).toHaveLength(1);
  });

  it("says nothing of the sort for plain notes", () => {
    render(<Notes notes={[notes[0] as (typeof notes)[0]]} />);

    expect(screen.queryByText(t("historyReplaced"), { exact: false })).toBeNull();
  });
});

describe("Notes, a note marked important", () => {
  const at = "2026-08-01T10:00:00Z";
  const notes = [
    { id: "key", at, body: "decided to keep the cache" },
    { id: "plain", at, body: "just a word" },
  ];
  const marks = { key: { at, by: "dev_agent" } };

  it("shows the mark and a button that takes it off by the note's id", async () => {
    const off = vi.fn();
    render(<Notes notes={notes} marks={marks} onUnmark={off} />);
    const [key, plain] = screen.getAllByRole("listitem");

    expect(
      within(key as HTMLElement).getByText(t("layerImportant"), { exact: false }),
    ).toBeTruthy();
    expect(
      within(plain as HTMLElement).queryByText(t("layerImportant"), { exact: false }),
    ).toBeNull();
    expect(
      within(plain as HTMLElement).queryByRole("button", { name: t("layerUnmark") }),
    ).toBeNull();
    await userEvent.click(
      within(key as HTMLElement).getByRole("button", { name: t("layerUnmark") }),
    );

    expect(off).toHaveBeenCalledTimes(1);
    expect(off).toHaveBeenCalledWith("key");
  });

  it("shows the mark and no button when nobody can take it off", () => {
    render(<Notes notes={notes} marks={marks} />);

    expect(screen.getAllByText(t("layerImportant"), { exact: false })).toHaveLength(1);
    expect(screen.queryByRole("button", { name: t("layerUnmark") })).toBeNull();
  });

  it("shows neither while no note is marked", () => {
    render(<Notes notes={notes} marks={{}} onUnmark={vi.fn()} />);

    expect(screen.queryByText(t("layerImportant"), { exact: false })).toBeNull();
    expect(screen.queryByRole("button", { name: t("layerUnmark") })).toBeNull();
  });

  it("reaches the task log through the task's own marks", async () => {
    const off = vi.fn();
    const task = base({
      log: notes,
      marks: marks as unknown as Task["marks"],
    });
    render(<TaskLog task={task} onGo={go} onUnmark={off} />);

    await userEvent.click(screen.getByRole("button", { name: t("layerUnmark") }));

    expect(off).toHaveBeenCalledWith("key");
  });
});

describe("LayerPr, changing the record", () => {
  it("does not leave the commits of the one before", async () => {
    const commit = (hash: string, subject: string) => ({
      tip: "branch",
      branch: "b",
      commit: "abcdef1234567",
      base: "main",
      count: 1,
      behindBase: null,
      mergedBy: null,
      upstream: null,
      commits: [{ hash, subject, body: "", author: "Ana", at: null, files: [], moreFiles: 0 }],
    });
    ipc.answers.pr_commits = (args: { branch: string }) =>
      args.branch === "one"
        ? { found: "read", folder: "/w", line: commit("1111111aaaa", "subject of one") }
        : new Promise(() => {});
    const task = base({
      records: [
        rec("r1", "pr", "open", { repo: "o/r", branch: "one" }),
        rec("r2", "pr", "open", { repo: "o/r", branch: "two" }),
      ],
    });
    const view = render(<LayerPr task={task} record="r1" onGo={go} />);
    expect(await screen.findByText(/subject of one/)).toBeTruthy();

    view.rerender(<LayerPr task={task} record="r2" onGo={go} />);

    expect(screen.queryByText(/subject of one/)).toBeNull();
  });
});

describe("Detail, where the focus goes", () => {
  it("returns to the card when the page changes, not when the history filter does", async () => {
    ipc.answers.task_layers = layers;
    ipc.answers.task_story = { id: "01A", pages: [] };
    render(
      <Detail
        task={base()}
        lists={[]}
        known={[]}
        onCollapse={vi.fn()}
        onPatch={vi.fn()}
        onComplete={vi.fn()}
        onDiscard={vi.fn()}
        onReopen={vi.fn()}
        onStillOpen={vi.fn()}
        onErase={vi.fn()}
        onFold={vi.fn()}
        onReadAs={vi.fn()}
        onClose={vi.fn()}
      />,
    );
    await userEvent.click(await screen.findByRole("button", { name: t("layerHistory") }));
    const select = await screen.findByLabelText(t("layerShow"));
    select.focus();
    expect(document.activeElement).toBe(select);

    await userEvent.selectOptions(select, "s2");

    expect(document.activeElement).toBe(select);
  });
});

describe("aheadOf", () => {
  const withNext = (upNext: AheadStep[]): Layers => ({ ...layers, upNext });

  it("follows the order the core worked out, not the order of the steps", () => {
    const next = withNext([
      { step: "s4", why: "failedPr" },
      { step: "s2", why: "doing" },
      { step: "s1", why: "todo" },
    ]);

    expect(aheadOf(base(), next).map((one) => [one.step, one.text, one.why])).toEqual([
      ["s4", "step four text", "failedPr"],
      ["s2", "step two text", "doing"],
      ["s1", "step one text", "todo"],
    ]);
  });

  it("leaves out a step the task no longer holds", () => {
    const next = withNext([
      { step: "gone", why: "important" },
      { step: "s1", why: "todo" },
    ]);

    expect(aheadOf(base(), next).map((one) => one.step)).toEqual(["s1"]);
  });

  it("carries who marked the step, and only for a marked one", () => {
    const task = base({ marks: { s2: { at: "2026-08-01T10:00:00Z", by: "dev_a" } } });
    const next = withNext([
      { step: "s2", why: "important" },
      { step: "s1", why: "todo" },
    ]);

    expect(aheadOf(task, next).map((one) => one.markedBy)).toEqual(["dev_a", undefined]);
  });

  it("is empty without layers", () => {
    expect(aheadOf(base())).toEqual([]);
  });
});

describe("UpNext", () => {
  const items = (task: Task, upNext: AheadStep[]) => aheadOf(task, { ...layers, upNext });

  it("tells why each step is next", () => {
    const task = base({ marks: { s5: { at: "2026-08-01T10:00:00Z", by: "dev_a" } } });
    render(
      <UpNext
        task={task}
        onGo={go}
        items={items(task, [
          { step: "s4", why: "failedPr" },
          { step: "s1", why: "openIssue" },
          { step: "s5", why: "important" },
          { step: "s2", why: "doing" },
          { step: "s3", why: "todo" },
        ])}
      />,
    );

    expect(screen.getByText(`· ${t("layerWhyFailedPr")}`).className).toContain("text-hue-red");
    expect(screen.getByText(`· ${t("layerWhyOpenIssue")}`).className).not.toContain("text-hue-red");
    expect(screen.getByText(`· ${t("layerMarkedByYou")}`)).toBeTruthy();
    expect(screen.getByText(`· ${t("layerStageDoing")}`)).toBeTruthy();
    expect(screen.getByText(`· ${t("layerStageTodo")}`)).toBeTruthy();
    expect(screen.getAllByTitle(t("layerImportant"))).toHaveLength(3);
  });

  it("says a part with every step ticked is to be said done", () => {
    const task = base();
    const part: PartLayer = {
      id: "p1",
      title: "The ticked part",
      stage: "doing",
      done: 2,
      all: 2,
      failed: 0,
      issues: 0,
      important: 0,
      alert: false,
      forPerson: false,
      prs: [],
    };
    const upNext: AheadStep[] = [{ part: "p1", why: "sayDone" }];
    render(
      <UpNext task={task} onGo={go} items={aheadOf(task, { ...layers, parts: [part], upNext })} />,
    );

    expect(screen.getByText(/The ticked part/)).toBeTruthy();
    expect(screen.getByText(`· ${t("layerWhySayDone")}`)).toBeTruthy();
  });

  it("says important alone when nobody marked the step", () => {
    const task = base();
    render(
      <UpNext task={task} onGo={go} items={items(task, [{ step: "s1", why: "important" }])} />,
    );

    expect(screen.getByText(`· ${t("layerImportant")}`)).toBeTruthy();
  });

  it("draws the steps in the given order", () => {
    const task = base();
    render(
      <UpNext
        task={task}
        onGo={go}
        items={items(task, [
          { step: "s4", why: "doing" },
          { step: "s1", why: "todo" },
        ])}
      />,
    );

    const rows = screen.getAllByRole("listitem").map((one) => one.textContent ?? "");
    expect(rows[0]).toContain("step four text");
    expect(rows[1]).toContain("step one text");
  });

  it("draws nothing for an empty list", () => {
    const { container } = render(<UpNext task={base()} onGo={go} items={[]} />);

    expect(container.textContent).toBe("");
  });

  it("draws nothing for a closed task", () => {
    const task = base({ status: "done" });
    const { container } = render(
      <UpNext task={task} onGo={go} items={items(task, [{ step: "s1", why: "todo" }])} />,
    );

    expect(container.textContent).toBe("");
  });
});
