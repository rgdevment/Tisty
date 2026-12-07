import { describe, expect, it } from "vitest";
import type { Task } from "../core";
import {
  bornAt,
  importantOf,
  notesOn,
  openStage,
  orderedSteps,
  type RecordStage,
  ranked,
  recordsOf,
  repoOf,
  stepNumber,
  type TaskRecord,
} from "../layered";

const rec = (id: string, stage: RecordStage, more: Partial<TaskRecord> = {}): TaskRecord => ({
  id,
  kind: "pr",
  title: `title ${id}`,
  stage,
  at: "2026-08-01T10:00:00Z",
  by: "dev_a",
  ...more,
});

const task = (more: Partial<Task> = {}): Task => ({
  id: "01A",
  title: "ship it",
  status: "open",
  priority: "unset",
  order: "a0",
  ...more,
});

describe("openStage", () => {
  it("counts everything but merged, solved and discarded as open", () => {
    const all: RecordStage[] = ["open", "failed", "fixed", "merged", "solved", "discarded"];

    expect(all.filter(openStage)).toEqual(["open", "failed", "fixed"]);
  });
});

describe("ranked", () => {
  it("reads failed, open, fixed, solved, merged and discarded, then by time", () => {
    const sorted = ranked([
      rec("merged", "merged"),
      rec("discarded", "discarded"),
      rec("late-open", "open", { at: "2026-08-03T00:00:00Z" }),
      rec("solved", "solved"),
      rec("fixed", "fixed"),
      rec("early-open", "open", { at: "2026-08-02T00:00:00Z" }),
      rec("failed", "failed"),
    ]);

    expect(sorted.map((one) => one.id)).toEqual([
      "failed",
      "early-open",
      "late-open",
      "fixed",
      "solved",
      "merged",
      "discarded",
    ]);
  });

  it("leaves the list it was given as it was", () => {
    const given = [rec("a", "merged"), rec("b", "failed")];
    ranked(given);

    expect(given.map((one) => one.id)).toEqual(["a", "b"]);
  });
});

describe("recordsOf", () => {
  const all = task({
    records: [
      rec("p1", "merged", { step: "s1" }),
      rec("p2", "failed", { step: "s2" }),
      rec("i1", "open", { kind: "issue", step: "s1" }),
      rec("p3", "open"),
    ],
  });

  it("filters by kind and ranks them", () => {
    expect(recordsOf(all, "pr").map((one) => one.id)).toEqual(["p2", "p3", "p1"]);
  });

  it("narrows to a step when one is given", () => {
    expect(recordsOf(all, "pr", "s1").map((one) => one.id)).toEqual(["p1"]);
    expect(recordsOf(all, "issue", "s1").map((one) => one.id)).toEqual(["i1"]);
    expect(recordsOf(all, "pending")).toEqual([]);
  });

  it("is empty for a task with no records", () => {
    expect(recordsOf(task(), "pr")).toEqual([]);
  });
});

describe("orderedSteps and stepNumber", () => {
  const steps = [
    { id: "b", text: "second", done: false, order: "a1" },
    { id: "a", text: "first", done: false, order: "a0" },
    { id: "c", text: "third", done: false, order: "a2" },
  ];
  const t = task({ steps });

  it("sorts by the order key without touching the task", () => {
    expect(orderedSteps(t).map((one) => one.id)).toEqual(["a", "b", "c"]);
    expect(t.steps?.map((one) => one.id)).toEqual(["b", "a", "c"]);
  });

  it("numbers from one, and says nothing for a step that is not there", () => {
    expect(stepNumber(t, "a")).toBe(1);
    expect(stepNumber(t, "c")).toBe(3);
    expect(stepNumber(t, "zzz")).toBeNull();
    expect(stepNumber(t, undefined)).toBeNull();
  });

  it("copes with a task without steps", () => {
    expect(orderedSteps(task())).toEqual([]);
  });
});

describe("notesOn", () => {
  const steps = [
    { id: "s1", text: "one", done: false, order: "a0" },
    { id: "s2", text: "two", done: false, order: "a1" },
  ];
  const log = [
    { id: "1", at: "2026-08-01T10:00:00Z", body: "on step", step: "s1" },
    { id: "2", at: "2026-08-01T11:00:00Z", body: "on the task" },
    { id: "3", at: "2026-08-01T12:00:00Z", body: "   ", step: "s1" },
    { id: "4", at: "2026-08-01T13:00:00Z", body: "on another", step: "s2" },
  ];

  it("takes the notes of a step and skips the blank ones", () => {
    expect(notesOn(task({ log, steps }), "s1").map((one) => one.id)).toEqual(["1"]);
  });

  it("takes the notes that belong to no step with null", () => {
    expect(notesOn(task({ log, steps }), null).map((one) => one.id)).toEqual(["2"]);
  });

  it("is empty without a log", () => {
    expect(notesOn(task(), null)).toEqual([]);
  });
});

describe("importantOf", () => {
  const t = task({
    steps: [{ id: "s1", text: "write it", done: false, order: "a0" }],
    records: [rec("r1", "open", { step: "s1", title: "the fix" })],
    marks: {
      s1: { at: "2026-08-01T10:00:00Z", by: "dev_a" },
      r1: { at: "2026-08-02T10:00:00Z", by: "dev_a" },
      gone: { at: "2026-08-03T10:00:00Z", by: "dev_a" },
    },
  });

  it("resolves steps and records, drops what is gone and puts the latest mark first", () => {
    const got = importantOf(t);

    expect(got.map((one) => one.target)).toEqual(["r1", "s1"]);
    expect(got[0]).toMatchObject({ text: "the fix", step: "s1" });
    expect(got[0]?.record?.id).toBe("r1");
    expect(got[1]).toMatchObject({ text: "write it", step: "s1" });
    expect(got[1]?.record).toBeUndefined();
  });

  it("is empty without marks", () => {
    expect(importantOf(task())).toEqual([]);
  });
});

describe("bornAt", () => {
  it("reads the time out of the first ten letters of a ULID", () => {
    // 01ARZ3NDEK is the time part of the ULID spec's example
    expect(bornAt("01ARZ3NDEKTSV4RRFFQ69G5FAV")?.getTime()).toBe(1469922850259);
  });

  it("reads lowercase the same", () => {
    expect(bornAt("01arz3ndektsv4rrffq69g5fav")?.getTime()).toBe(1469922850259);
  });

  it("says nothing for an id that is not one", () => {
    expect(bornAt("not-a-ulid-at-all")).toBeNull();
    expect(bornAt("01A")).toBeNull();
  });
});

describe("repoOf", () => {
  const at = (url?: string, repo?: string): TaskRecord => ({
    id: "r",
    kind: "pr",
    title: "t",
    stage: "open",
    at: "2026-08-01T10:00:00Z",
    by: "d",
    url,
    repo,
  });

  it("keeps the repository the record said", () => {
    expect(repoOf(at("https://github.com/o/r/pull/3", "mine/own"))).toBe("mine/own");
  });

  it("reads a GitHub pull request link as host/owner/repo", () => {
    expect(repoOf(at("https://github.com/o/r/pull/3"))).toBe("github.com/o/r");
    expect(repoOf(at("https://github.com/o/r/pull/3/files"))).toBe("github.com/o/r");
  });

  it("reads a GitLab merge request link, nested groups included", () => {
    expect(repoOf(at("https://gitlab.com/g/sub/r/-/merge_requests/9"))).toBe("gitlab.com/g/sub/r");
  });

  it("says nothing for a link that is no pull request, or no link", () => {
    expect(repoOf(at("https://example.com/page"))).toBeNull();
    expect(repoOf(at("https://github.com/o/r/issues/3"))).toBeNull();
    expect(repoOf(at())).toBeNull();
  });
});

describe("notesOn, a note on a step the task no longer holds", () => {
  const t = task({
    steps: [{ id: "s1", text: "kept", done: false, order: "a0" }],
    log: [
      { id: "1", at: "2026-08-01T10:00:00Z", body: "on a kept step", step: "s1" },
      { id: "2", at: "2026-08-01T11:00:00Z", body: "on a gone step", step: "gone" },
    ],
  });

  it("belongs to the task's own log", () => {
    expect(notesOn(t, null).map((one) => one.id)).toEqual(["2"]);
  });

  it("is on no step", () => {
    expect(notesOn(t, "gone")).toEqual([]);
    expect(notesOn(t, "s1").map((one) => one.id)).toEqual(["1"]);
  });
});
