import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  openFilesSettings,
  type PrCommits,
  prCommits,
  type RepoChosen,
  repoChoose,
} from "../gitReading";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.answer = () => Promise.resolve(null);
});

describe("git reading", () => {
  it("asks pr_commits with the repo, the branch and the commit", async () => {
    const found: PrCommits = { found: "noFolder" };
    ipc.answer = () => Promise.resolve(found);
    const got = await prCommits("github.com/acme/tool", "feat/x", "a1b2c3d");
    expect(got).toEqual(found);
    expect(ipc.calls).toEqual([
      {
        cmd: "pr_commits",
        args: { repo: "github.com/acme/tool", branch: "feat/x", commit: "a1b2c3d" },
      },
    ]);
  });

  it("hands a noGit answer through with its folder", async () => {
    const found: PrCommits = { found: "noGit", folder: "/work/tool" };
    ipc.answer = () => Promise.resolve(found);
    expect(await prCommits("github.com/acme/tool", "feat/x", "a1b2c3d")).toEqual(found);
  });

  it("sends a missing branch or commit as null", async () => {
    await prCommits("github.com/acme/tool", null, null);
    expect(ipc.calls[0].args).toEqual({ repo: "github.com/acme/tool", branch: null, commit: null });
  });

  it("asks repo_choose with the repo and the folder", async () => {
    const chosen: RepoChosen = { chosen: "kept", folder: "/work/tool" };
    ipc.answer = () => Promise.resolve(chosen);
    const got = await repoChoose("github.com/acme/tool", "/work/tool/src");
    expect(got).toEqual(chosen);
    expect(ipc.calls).toEqual([
      { cmd: "repo_choose", args: { repo: "github.com/acme/tool", folder: "/work/tool/src" } },
    ]);
  });

  it("hands denied and otherOwner answers through with their folder and command", async () => {
    const denied: PrCommits = { found: "denied", folder: "/Users/a/Documents/tool" };
    ipc.answer = () => Promise.resolve(denied);
    expect(await prCommits("github.com/acme/tool", "feat/x", null)).toEqual(denied);
    const owned: PrCommits = {
      found: "otherOwner",
      folder: "/Volumes/D/tool",
      allow: "git config --global --add safe.directory /Volumes/D/tool",
    };
    ipc.answer = () => Promise.resolve(owned);
    expect(await prCommits("github.com/acme/tool", "feat/x", null)).toEqual(owned);
  });

  it("hands a denied choice through", async () => {
    const chosen: RepoChosen = { chosen: "denied" };
    ipc.answer = () => Promise.resolve(chosen);
    expect(await repoChoose("github.com/acme/tool", "/x")).toEqual(chosen);
  });

  it("opens the files settings page with no arguments", async () => {
    await openFilesSettings();
    expect(ipc.calls).toEqual([{ cmd: "open_files_settings", args: {} }]);
  });

  it("lets a refusal through", async () => {
    ipc.answer = () => Promise.reject({ code: "internal" });
    await expect(repoChoose("github.com/acme/tool", "/x")).rejects.toEqual({ code: "internal" });
  });
});
