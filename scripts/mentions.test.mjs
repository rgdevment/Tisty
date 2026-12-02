import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const windows = process.platform === "win32";
const gitBash = windows && join(process.env.ProgramFiles ?? "C:\\Program Files", "Git", "bin", "bash.exe");
const bash = gitBash && existsSync(gitBash) ? gitBash : "bash";
const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const posix = (path) => path.replaceAll("\\", "/");
const script = posix(here("./mentions.sh"));
const env = Object.fromEntries(
  Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_") && name !== "GITHUB_ACTIONS"),
);
env.GIT_TERMINAL_PROMPT = "0";

const made = [];
const scratch = (name) => {
  const dir = mkdtempSync(join(tmpdir(), `${name}-`));
  made.push(dir);
  return dir;
};
const emptyConfig = join(scratch("mentions-config"), "gitconfig");
writeFileSync(emptyConfig, "");
const gitEnv = {
  ...env,
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_CONFIG_GLOBAL: emptyConfig,
};
after(() => {
  for (const dir of made) rmSync(dir, { recursive: true, force: true });
});

const run = (args, { input, cwd = process.cwd(), extra = {} } = {}) =>
  spawnSync(bash, [script, ...args], {
    cwd,
    env: { ...env, ...extra },
    input,
    encoding: "utf8",
  });

const git = (cwd, ...args) => {
  const ran = spawnSync("git", args, { cwd, env: gitEnv, encoding: "utf8" });
  assert.equal(ran.status, 0, ran.stderr);
  return ran.stdout.trim();
};

const repo = () => {
  const dir = scratch("mentions-repo");
  git(dir, "init", "-q");
  git(dir, "config", "user.name", "Tester");
  git(dir, "config", "user.email", "tester@example.com");
  git(dir, "config", "commit.gpgsign", "false");
  git(dir, "commit", "-q", "--allow-empty", "-m", "chore: base");
  return dir;
};

const branch = (name) => run(["--branch", name]);
const title = (text) => run(["--title", text]);
const body = (text) => run(["--body"], { input: text });
const paths = (...list) => run(["--paths"], { input: `${list.join("\n")}\n` });

const passes = (ran) => {
  assert.equal(ran.status, 0, ran.stdout + ran.stderr);
  assert.equal(ran.stdout, "");
};
const fails = (ran, pattern) => {
  assert.equal(ran.status, 1, ran.stdout + ran.stderr);
  assert.match(ran.stdout, /^x {2}Thanks! Please leave /);
  if (pattern) assert.match(ran.stdout, pattern);
};

for (const name of [
  "ci/keep-tool-mentions-out",
  "docs/news-3-6-0",
  "fix/hooks-gemini-extension",
  "feat/hooks-windsurf-opencode",
  "docs/release-1-51",
  "feat/issue-49",
  "feat/decade-defaced",
  "fix/cursor-jumps-after-paste",
  "docs/news-what-3.5.0-brings",
  "rgdevment/fix-winget-manifest-1-28",
  "docs/news-3.3.1",
  "fix/release-3.3.0",
  "docs/news-3.3.0",
  "docs/news-3.2.2",
  "build/winget-3.2.1",
  "docs/screenshots-3.0",
  "perf/panel-latency-2",
  "style/theme-refresh-2",
  "rgdevment/release-3.0.2",
  "rgdevment/release-3.0.1",
  "rgdevment/stable-3.0",
  "rgdevment/ubuntu-24.04",
  "rgdevment/readme-3",
  "rgdevment/symphonia-0-6",
  "feat/stage-0-core-spec",
  "feat/3.0-skeleton",
  "issue/56",
  "feat/issue-48",
  "feat/arm-64-support",
  "feat/news-2.13.0",
  "build/tauri-build-for-rust-1-100",
  "feat/news-2-10-0",
  "rgdevment/feat-news-2-8-0",
  "feat/news-2-7-0",
  "feat/news-2-6-1",
  "ci/pin-ubuntu-24.04",
  "docs/guide-1-52",
  "fix/curve25519-dalek-5.1.0",
  "chore/pin-15-tool-skills",
  "chore/zip-9-7-3",
  "feat/hooks-qwen-factory",
]) {
  test(`branch ${name} passes`, () => {
    passes(branch(name));
  });
}

for (const name of [
  "feat/claude-fix-123-a1b2c3",
  "claude/fix-login",
  "feat/data-folder-51b722",
  "feat/thing-1234567",
  "cursor/fix-x",
  "feat/issue-142-functionality-e8b168",
  "feat/heuristic-almeida-9172ed",
]) {
  test(`branch ${name} fails`, () => {
    fails(branch(name), /branch name/);
  });
}

test("a branch hash is reported once, with the branch name", () => {
  const ran = branch("feat/thing-1234567");
  assert.equal(ran.stdout.match(/Please leave/g).length, 1);
  assert.match(ran.stdout, /\n {2}feat\/thing-1234567\n/);
});

const clean = [
  "feat(agents): read by Codex",
  "feat(skills): Tisty carries its six skills and writes them for Claude Code, plugin or not (#118)",
  "fix(hooks): Gemini CLI's Tisty extension is detected like the Claude Code plugin, so no hook runs twice (#90)",
];
for (const text of clean) {
  test(`title passes: ${text}`, () => {
    passes(title(text));
  });
}

for (const text of ["feat(x): add sync, generated with Claude Code", "fix: made with GPT-5"]) {
  test(`title fails: ${text}`, () => {
    fails(title(text), /pull request's title/);
  });
}

test("a title without a value is a usage error", () => {
  assert.equal(run(["--title"]).status, 2);
});

test("a body with a trailer on the third line fails", () => {
  fails(body("Adds sync.\n\nCo-Authored-By: Claude <noreply@anthropic.com>\n"), /pull request's description/);
});

test("a body with a session link fails", () => {
  const ran = body("Adds sync.\nhttps://claude.ai/code/session_01ABCDEFGHIJKLMNOPQRSTUV\n");
  fails(ran);
  assert.match(ran.stdout, /\n {2}https:\/\/claude\.ai\/code\//);
});

test("a body naming tools as features passes", () => {
  passes(body("Agents\n\nCodex and Cursor are detected as agents.\nEach one gets its own settings page.\n"));
});

test("a body with product prose passes", () => {
  passes(body('Its card said "Read by Codex" and carried a code'));
});

test("an empty body passes", () => {
  passes(body(""));
});

test("GITHUB_ACTIONS turns the line into an error annotation", () => {
  const ran = run(["--branch", "claude/fix-login"], {
    extra: { GITHUB_ACTIONS: "true" },
  });
  assert.equal(ran.status, 1);
  assert.match(ran.stdout, /^::error::Thanks! Please leave /);
});

for (const path of [
  "CLAUDE.md",
  "docs/AGENTS.md",
  "sub/GEMINI.md",
  ".claude/settings.json",
  ".agents/skills/x/SKILL.md",
  ".cursor/rules/a.mdc",
  ".mcp.json",
  ".github/copilot-instructions.md",
  "MIGRATION_PLAN.md",
  "notes/refactor.plan.md",
  "plans/next.md",
  "audits/deps.md",
  "HANDOFF.md",
  "crates/tisty-core/src/agents/CLAUDE.md",
]) {
  test(`path ${path} fails`, () => {
    fails(paths(path), new RegExp(`out ${path.replaceAll(".", ".")},`));
  });
}

for (const path of [
  "src/plan.rs",
  "crates/tisty-core/src/agents.rs",
  "README.md",
  "docs/planning-notes.txt",
  "crates/tisty-core/src/agents/fixtures/AGENTS.md",
  "crates/tisty-core/src/agents/fixtures/CLAUDE.md",
]) {
  test(`path ${path} passes`, () => {
    passes(paths(path));
  });
}

test("a list reports each bad path once and skips the good ones", () => {
  const ran = paths("README.md", "CLAUDE.md", "src/plan.rs", ".mcp.json", "docs/planning-notes.txt");
  fails(ran);
  assert.equal(ran.stdout.match(/Please leave out/g).length, 2);
  assert.match(ran.stdout, /out CLAUDE\.md,/);
  assert.match(ran.stdout, /out \.mcp\.json,/);
});

test("a list holding a fixture and a bad path reports only the bad one", () => {
  const ran = paths("crates/tisty-core/src/agents/fixtures/AGENTS.md", "CLAUDE.md");
  fails(ran);
  assert.equal(ran.stdout.match(/Please leave out/g).length, 1);
  assert.match(ran.stdout, /out CLAUDE\.md,/);
  assert.doesNotMatch(ran.stdout, /fixtures/);
});

test("commit subjects without a credit pass", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", "feat: add x");
  passes(run(["HEAD~1..HEAD"], { cwd: dir }));
});

test("a commit subject with a credit fails and names the commit", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", "feat: add x, generated with Claude Code");
  const sha = git(dir, "rev-parse", "--short", "HEAD");
  fails(run(["HEAD~1..HEAD"], { cwd: dir }), new RegExp(`commit subject ${sha}`));
});

test("a revision that does not exist fails", () => {
  const ran = run(["nope..HEAD"], { cwd: repo() });
  assert.equal(ran.status, 1);
  assert.match(ran.stdout, /^x {2}the commits in nope..HEAD could not be listed/);
});

test("no arguments is a usage error", () => {
  assert.equal(run([]).status, 2);
});

test("a branch without a name is a usage error", () => {
  assert.equal(run(["--branch"]).status, 2);
});

test("an unknown flag is a usage error", () => {
  assert.equal(run(["--nope"]).status, 2);
});
