import { invoke } from "@tauri-apps/api/core";
import type { LogEntry, Step, Task } from "./core";

export type StepStage = "todo" | "doing" | "done" | "said" | "discarded";
export type RecordKind = "pr" | "issue" | "pending";
export type RecordStage = "open" | "failed" | "fixed" | "merged" | "solved" | "discarded";

export interface StepDropped {
  why: string;
  at: string;
  by: string;
  via?: string;
}

export interface TaskMark {
  at: string;
  by: string;
  via?: string;
}

export interface TaskRecord {
  id: string;
  step?: string;
  kind: RecordKind;
  title: string;
  url?: string;
  stage: RecordStage;
  why?: string;
  repo?: string;
  branch?: string;
  commit?: string;
  at: string;
  by: string;
  via?: string;
}

declare module "./core" {
  interface Step {
    by_agent?: boolean;
    dropped?: StepDropped;
    paged?: boolean;
  }
  interface LogEntry {
    step?: string;
  }
  interface Volume {
    steps_discarded?: number;
  }
  interface Task {
    records?: TaskRecord[];
    marks?: Record<string, TaskMark>;
    layered?: boolean;
  }
}

export interface StepLayer {
  id: string;
  stage: StepStage;
  prs: number;
  issues: number;
  pending: number;
  notes: number;
  page?: { id: string; file: string };
}

export interface Layers {
  steps: StepLayer[];
  closedWith?: string;
}

/// Read from the pull request's own link when the record never said its repository.
export const repoOf = (record: TaskRecord): string | null => {
  if (record.repo) return record.repo;
  const found = /^https?:\/\/([^/]+)\/(.+?)\/(?:-\/)?(?:pull|pulls|merge_requests)\/\d+/.exec(
    record.url ?? "",
  );
  return found ? `${found[1]}/${found[2]}`.replace(/\.git$/, "") : null;
};

export const taskLayers = (id: string): Promise<Layers> => invoke("task_layers", { id });

export const openStage = (stage: RecordStage): boolean =>
  stage !== "merged" && stage !== "solved" && stage !== "discarded";

// The same order the agent reads them in: what failed first, what is merged or set aside last.
const RANK: Record<RecordStage, number> = {
  failed: 0,
  open: 1,
  fixed: 2,
  solved: 3,
  merged: 4,
  discarded: 5,
};

export const ranked = (records: readonly TaskRecord[]): TaskRecord[] =>
  [...records].sort((a, b) => RANK[a.stage] - RANK[b.stage] || a.at.localeCompare(b.at));

export const recordsOf = (task: Task, kind: RecordKind, step?: string): TaskRecord[] =>
  ranked(
    (task.records ?? []).filter(
      (one) => one.kind === kind && (step === undefined || one.step === step),
    ),
  );

export const orderedSteps = (task: Task): Step[] =>
  [...(task.steps ?? [])].sort((a, b) => (a.order < b.order ? -1 : a.order > b.order ? 1 : 0));

export const stepNumber = (task: Task, step?: string): number | null => {
  const at = orderedSteps(task).findIndex((one) => one.id === step);
  return at < 0 ? null : at + 1;
};

const written = (entry: LogEntry) => entry.body.trim().length > 0;

// A note on a step the task no longer holds would show nowhere, so the task's own log keeps it.
export const notesOn = (task: Task, step: string | null): LogEntry[] => {
  const held = new Set((task.steps ?? []).map((one) => one.id));
  const on = (entry: LogEntry) => (entry.step && held.has(entry.step) ? entry.step : null);
  return (task.log ?? []).filter((entry) => written(entry) && on(entry) === step);
};

export interface Important {
  target: string;
  text: string;
  step?: string;
  record?: TaskRecord;
  marked: TaskMark;
}

export const importantOf = (task: Task): Important[] =>
  Object.entries(task.marks ?? {})
    .flatMap(([target, marked]): Important[] => {
      const step = task.steps?.find((one) => one.id === target);
      if (step) return [{ target, text: step.text, step: step.id, marked }];
      const record = task.records?.find((one) => one.id === target);
      if (record) return [{ target, text: record.title, step: record.step, record, marked }];
      return [];
    })
    .sort((a, b) => b.marked.at.localeCompare(a.marked.at));

const CROCKFORD = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const TIME_LETTERS = 10;

export const bornAt = (id: string): Date | null => {
  let ms = 0;
  for (const letter of id.slice(0, TIME_LETTERS).toUpperCase()) {
    const value = CROCKFORD.indexOf(letter);
    if (value < 0) return null;
    ms = ms * 32 + value;
  }
  return id.length >= TIME_LETTERS ? new Date(ms) : null;
};
