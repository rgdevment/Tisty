import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RecordStanding } from "../gitReading";
import type { RecordStage, TaskRecord } from "../layered";
import { fill, perCount, t } from "../locales";
import { GitLabel, RecordRow, standingWords } from "../ui/LayerBits";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: null as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return Promise.resolve(ipc.answer);
  },
}));

beforeEach(() => {
  ipc.calls = [];
  ipc.answer = null;
});

afterEach(cleanup);

const record = (over: Partial<TaskRecord> = {}): TaskRecord => ({
  id: "r1",
  kind: "pr",
  title: "Export the data",
  stage: "open" as RecordStage,
  repo: "github.com/o/r",
  branch: "feat/x",
  at: "2026-12-11T10:00:00Z",
  by: "dev_me",
  ...over,
});

const standings = (): typeof ipc.calls => ipc.calls.filter((one) => one.cmd === "record_standing");

describe("standingWords", () => {
  it("says each standing in the person's language", () => {
    expect(standingWords({ said: "notPushed", commits: 1 })).toBe(perCount("gitNotPushed", 1));
    expect(standingWords({ said: "notPushed", commits: 3 })).toBe(perCount("gitNotPushed", 3));
    expect(standingWords({ said: "merged" })).toBe(t("gitMerged"));
    expect(standingWords({ said: "gone" })).toBe(t("gitGone"));
    expect(standingWords({ said: "pushed" })).toBe(t("gitPushed"));
    expect(standingWords({ said: "unchecked" })).toBe(t("gitUnchecked"));
    expect(standingWords({ said: "renamed", branch: "feat/y" })).toBe(fill("gitRenamed", "feat/y"));
  });

  it("names the worktree with uncommitted changes after the standing", () => {
    const read: RecordStanding = { said: "pushed", dirtyIn: "C:/work/tree" };
    expect(standingWords(read)).toBe(`${t("gitPushed")} · ${fill("gitDirty", "C:/work/tree")}`);
  });
});

describe("GitLabel", () => {
  it("shows the label of an open pull request that names its repo", async () => {
    ipc.answer = { said: "notPushed", commits: 2 };
    const { container } = render(<GitLabel record={record()} />);
    await waitFor(() => expect(container.querySelector("[data-git-label]")).not.toBeNull());
    const label = container.querySelector("[data-git-label]") as HTMLElement;
    expect(label.textContent).toBe(perCount("gitNotPushed", 2));
    expect(label.getAttribute("title")).toBe(t("gitAsOf"));
    expect(standings()).toHaveLength(1);
    expect(standings()[0].args).toEqual({
      repo: "github.com/o/r",
      branch: "feat/x",
      commit: null,
      url: null,
    });
  });

  it("asks with the link alone when the record has only a url", async () => {
    ipc.answer = { said: "pushed" };
    const { container } = render(
      <GitLabel record={record({ repo: undefined, url: "https://github.com/o/r/pull/9" })} />,
    );
    await waitFor(() => expect(container.querySelector("[data-git-label]")).not.toBeNull());
    expect(standings()[0].args.url).toBe("https://github.com/o/r/pull/9");
  });

  it.each(["merged", "solved", "discarded"] as RecordStage[])(
    "shows nothing and asks nothing for a %s record",
    async (stage) => {
      ipc.answer = { said: "pushed" };
      const { container } = render(<GitLabel record={record({ stage })} />);
      await new Promise((done) => setTimeout(done, 20));
      expect(container.querySelector("[data-git-label]")).toBeNull();
      expect(standings()).toHaveLength(0);
    },
  );

  it("shows nothing for an issue or a record with no repo and no link", async () => {
    ipc.answer = { said: "pushed" };
    const issue = render(<GitLabel record={record({ kind: "issue" })} />);
    const bare = render(<GitLabel record={record({ repo: undefined })} />);
    await new Promise((done) => setTimeout(done, 20));
    expect(issue.container.querySelector("[data-git-label]")).toBeNull();
    expect(bare.container.querySelector("[data-git-label]")).toBeNull();
    expect(standings()).toHaveLength(0);
  });

  it("shows nothing when the answer is empty or fails", async () => {
    ipc.answer = null;
    const { container } = render(<GitLabel record={record()} />);
    await waitFor(() => expect(standings()).toHaveLength(1));
    await new Promise((done) => setTimeout(done, 20));
    expect(container.querySelector("[data-git-label]")).toBeNull();
  });
});

describe("RecordRow", () => {
  it("carries the git label beside the stage for an open pull request only", async () => {
    ipc.answer = { said: "gone" };
    const open = render(
      <ul>
        <RecordRow record={record()} />
      </ul>,
    );
    await waitFor(() => expect(screen.getByText(t("gitGone"))).toBeTruthy());
    open.unmount();
    const merged = render(
      <ul>
        <RecordRow record={record({ stage: "merged" })} />
      </ul>,
    );
    await new Promise((done) => setTimeout(done, 20));
    expect(merged.container.querySelector("[data-git-label]")).toBeNull();
  });
});
