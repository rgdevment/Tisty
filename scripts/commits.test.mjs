import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const windows = process.platform === "win32";
const gitBash = windows && join(process.env.ProgramFiles ?? "C:\\Program Files", "Git", "bin", "bash.exe");
const bash = gitBash && existsSync(gitBash) ? gitBash : "bash";
const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const posix = (path) => path.replaceAll("\\", "/");
const script = posix(here("./commits.sh"));
const hook = posix(here("../hooks/commit-msg"));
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
const emptyConfig = join(scratch("commits-config"), "gitconfig");
writeFileSync(emptyConfig, "");
const gitEnv = { ...env, GIT_CONFIG_NOSYSTEM: "1", GIT_CONFIG_GLOBAL: emptyConfig };
after(() => {
  for (const dir of made) rmSync(dir, { recursive: true, force: true });
});

const run = (args, cwd = process.cwd(), command = script) =>
  spawnSync(bash, [command, ...args], { cwd, env, encoding: "utf8" });

const git = (cwd, ...args) => {
  const ran = spawnSync("git", args, { cwd, env: gitEnv, encoding: "utf8" });
  assert.equal(ran.status, 0, ran.stderr);
  return ran.stdout.trim();
};

const repo = () => {
  const dir = scratch("commits-repo");
  git(dir, "init", "-q");
  git(dir, "config", "user.name", "Tester");
  git(dir, "config", "user.email", "tester@example.com");
  git(dir, "config", "commit.gpgsign", "false");
  git(dir, "commit", "-q", "--allow-empty", "-m", "chore: start");
  git(dir, "tag", "base");
  return dir;
};

const subject = (text) => run(["--subject", text]);
const title = (text) => run(["--title", text]);
const padded = (head, length, tail = "") => head + "a".repeat(length - head.length - tail.length) + tail;

const passes = (ran) => {
  assert.equal(ran.status, 0, ran.stdout + ran.stderr);
  assert.match(ran.stdout, /^ok /);
};
const fails = (ran, pattern) => {
  assert.equal(ran.status, 1, ran.stdout + ran.stderr);
  assert.match(ran.stdout, /^x {2}/);
  if (pattern) assert.match(ran.stdout, pattern);
};

test("a conventional subject passes", () => {
  passes(subject("feat(ui): add the archive view"));
});

test("a breaking subject with a scope passes", () => {
  passes(subject("feat(ui)!: drop the old archive view"));
});

test("a breaking title with a scope passes", () => {
  passes(title("feat(ui)!: drop the old archive view"));
});

test("a breaking subject without a scope passes", () => {
  passes(subject("feat!: drop the old archive view"));
});

test("a subject with two breaking marks fails", () => {
  fails(subject("feat(ui)!!: drop it"), /does not read type/);
});

test("a subject with the breaking mark before the scope fails", () => {
  fails(subject("feat!(ui): drop it"), /does not read type/);
});

test("a subject without a type fails", () => {
  fails(subject("add the archive view"), /does not read type/);
});

test("a subject with an unknown type fails", () => {
  fails(subject("wip: add the archive view"), /does not read type/);
});

test("a revert subject written by git passes", () => {
  passes(subject('Revert "feat(ui): add the archive view"'));
});

test("a reapply subject written by git passes", () => {
  passes(subject('Reapply "feat(ui): add the archive view"'));
});

test("a revert subject followed by a squash number passes", () => {
  passes(subject('Revert "feat(ui): add the archive view" (#47)'));
});

test("a revert without quotes fails", () => {
  fails(subject("Revert feat(ui): add the archive view"), /does not read type/);
});

test("an https link in a subject fails", () => {
  fails(subject("docs: see https://example.com/page"), /links outside/);
});

test("an uppercase HTTP link in a subject fails", () => {
  fails(subject("docs: see HTTP://Example.com/page"), /links outside/);
});

test("an scp-style git remote in a subject fails", () => {
  fails(subject("chore: clone git@github.com:owner/repo.git"), /links outside/);
});

test("an issue of another repository in a subject fails", () => {
  fails(subject("fix: closes owner/repo#123"), /links outside/);
});

test("a bare domain in a subject passes", () => {
  passes(subject("docs: point to www.tisty.app"));
  passes(subject("docs: point to tisty.cl"));
});

test("an issue of this repository in a subject passes", () => {
  passes(subject("fix: closes #12"));
});

test("a subject of 112 characters passes", () => {
  passes(subject(padded("fix: ", 112)));
});

test("a subject of 113 characters fails", () => {
  fails(subject(padded("fix: ", 113)), /113 characters, keep it under 112/);
});

test("a subject of 117 characters ending in a squash number passes", () => {
  passes(subject(padded("fix: ", 117, " (#9)")));
});

test("a subject of 120 characters ending in a squash number passes", () => {
  passes(subject(padded("fix: ", 120, " (#9)")));
});

test("a subject of 121 characters ending in a squash number fails", () => {
  fails(subject(padded("fix: ", 121, " (#9)")), /121 characters, keep it under 120/);
});

test("accented characters are counted as characters and not as bytes", () => {
  const accented = (length) => `fix: ${"é".repeat(length - 5)}`;
  passes(subject(accented(112)));
  fails(subject(accented(113)), /113 characters/);
});

test("a title of 120 characters passes", () => {
  passes(title(padded("fix: ", 120)));
});

test("a title of 121 characters fails", () => {
  fails(title(padded("fix: ", 121)), /121 characters, keep it under 120/);
});

test("a revert title with a squash number passes", () => {
  passes(title('Revert "feat(ui): x" (#47)'));
});

test("a title that links outside the repository fails", () => {
  fails(title("docs: see https://example.com/page"), /links outside/);
});

test("a range with a commit that has a body fails", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", "fix: one thing", "-m", "and a second line");
  fails(run(["base..HEAD"], dir), /a commit is one line/);
});

test("a range with a revert commit written by git passes", () => {
  const dir = repo();
  const sha = git(dir, "rev-parse", "HEAD");
  git(dir, "commit", "-q", "--allow-empty", "-m", 'Revert "chore: start"', "-m", `This reverts commit ${sha}.`);
  passes(run(["base..HEAD"], dir));
});

test("a range with a 115 character subject ending in a squash number passes", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", padded("fix: ", 115, " (#12)"));
  passes(run(["base..HEAD"], dir));
});

test("a range with a 115 character subject and no squash number fails", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", padded("fix: ", 115));
  fails(run(["base..HEAD"], dir), /keep it under 112/);
});

test("a range with a bad subject fails", () => {
  const dir = repo();
  git(dir, "commit", "-q", "--allow-empty", "-m", "no type here");
  fails(run(["base..HEAD"], dir), /does not read type/);
});

const hooked = (message) => {
  const dir = repo();
  mkdirSync(join(dir, "scripts"));
  copyFileSync(here("./commits.sh"), join(dir, "scripts/commits.sh"));
  const file = join(dir, "MESSAGE");
  writeFileSync(file, message);
  return run([posix(file)], dir, hook);
};

test("the hook passes a one line message", () => {
  passes(hooked("feat: add the archive view\n"));
});

test("the hook refuses a normal message with a second line", () => {
  fails(hooked("feat: add the archive view\n\nwith some detail\n"), /a commit is one line/);
});

test("the hook passes a revert message with a body", () => {
  const sha = "a".repeat(40);
  passes(hooked(`Revert "feat: add the archive view"\n\nThis reverts commit ${sha}.\n`));
});

test("the hook still refuses a revert message with a link outside the repository", () => {
  fails(hooked('Revert "feat: see https://example.com/page"\n\nThis reverts commit abc.\n'), /links outside/);
});
