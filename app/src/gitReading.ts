import { invoke } from "@tauri-apps/api/core";

export type CommitTip = "branch" | "remote" | "commit";
export type FileChange = "added" | "modified" | "deleted" | "typeChanged" | "other";

export interface CommitFile {
  path: string;
  change: FileChange;
}

export interface BranchCommit {
  hash: string;
  subject: string;
  body: string;
  author: string;
  at: string | null;
  files: CommitFile[];
  moreFiles: number;
}

export type Fit = "clean" | "conflicts" | "alreadyIn" | "unknown";

export interface Merging {
  fit: Fit;
  ahead: number | null;
  lines: { new: number; inBase: number } | null;
}

export interface CommitLine {
  tip: CommitTip;
  branch: string | null;
  commit: string;
  base: string | null;
  count: number | null;
  behindBase: number | null;
  mergedBy: string | null;
  upstream: { ahead: number; behind: number } | null;
  merging?: Merging | null;
  commits: BranchCommit[];
}

export type PrCommits =
  | { found: "noFolder" }
  | { found: "read"; folder: string; line: CommitLine }
  | { found: "missing"; folder: string }
  | { found: "unread"; folder: string }
  | { found: "noGit"; folder: string }
  | { found: "denied"; folder: string }
  | { found: "otherOwner"; folder: string; allow: string };

export type RepoChosen =
  | { chosen: "kept"; folder: string }
  | { chosen: "other"; origin: string | null }
  | { chosen: "noRepo" }
  | { chosen: "denied" };

/// Read now from this computer's git, never kept and never from the network.
export const prCommits = (
  repo: string,
  branch: string | null,
  commit: string | null,
): Promise<PrCommits> => invoke("pr_commits", { repo, branch, commit });

export const repoChoose = (repo: string, folder: string): Promise<RepoChosen> =>
  invoke("repo_choose", { repo, folder });

/// Only macOS keeps a folder from Tisty this way; it opens the page where the person allows it.
export const openFilesSettings = (): Promise<void> => invoke("open_files_settings");

export interface RecordStanding {
  said: "notPushed" | "merged" | "gone" | "pushed" | "renamed" | "unchecked";
  commits?: number;
  branch?: string;
  dirtyIn?: string;
}

/// A label only, read from this computer's git as of its last fetch: it never holds anything back.
export const recordStanding = (record: {
  repo?: string;
  branch?: string;
  commit?: string;
  url?: string;
}): Promise<RecordStanding | null> =>
  invoke("record_standing", {
    repo: record.repo ?? null,
    branch: record.branch ?? null,
    commit: record.commit ?? null,
    url: record.url ?? null,
  });
