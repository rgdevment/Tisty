import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { load } from "js-yaml";

const workflow = (name) => load(readFileSync(new URL(`../.github/workflows/${name}`, import.meta.url), "utf8"));
const ci = workflow("ci.yml");
const sonar = workflow("outside-sonar.yml");

const scanOf = (job) => job.steps.find((step) => step.uses?.startsWith("SonarSource/sonarqube-scan-action@"));
const properties = (job) =>
  new Map(
    scanOf(job)
      .with.args.trim()
      .split(/\s+(?=-D)/)
      .map((one) => [one.slice(2, one.indexOf("=")), one.slice(one.indexOf("=") + 1)]),
  );

const bash = (script, env) => {
  const at = mkdtempSync(join(tmpdir(), "outside-checks-"));
  const file = join(at, "step.sh");
  writeFileSync(file, script);
  try {
    return spawnSync("bash", [file], { encoding: "utf8", env: { ...process.env, ...env } });
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
};
const said = 'gh() { [ "$2" = -X ] || { printf "%s" "${ALREADY:-}"; return; }; printf "%s\\n" "$@" >&2; }\n';
const posted = ({ stderr }) => /^state=(.*)$/m.exec(stderr)?.[1];

test("an outside pull request is analysed with the properties main is", () => {
  const main = properties(ci.jobs.sonar);
  const outside = properties(sonar.jobs.scan);
  const apart = new Set(["sonar.javascript.lcov.reportPaths"]);
  for (const [key, value] of main) if (!apart.has(key)) assert.equal(outside.get(key), value, key);
});

test("no property and no build tool of an outside pull request reaches the scanner", () => {
  const outside = properties(sonar.jobs.scan);
  assert.equal(outside.get("sonar.host.url"), "https://sonarcloud.io");
  assert.equal(outside.get("project.settings"), "/dev/null");
  assert.equal(outside.get("sonar.rust.clippy.enabled"), "false");
  assert.equal(outside.get("sonar.sca.enabled"), "false");
  assert.equal(outside.has("sonar.modules"), false);
});

test("the token reaches the scanner's step alone, and no shell is built from an expression", () => {
  const holds = [];
  for (const [id, job] of Object.entries(sonar.jobs))
    for (const step of job.steps) {
      if (JSON.stringify(step).includes("secrets.")) holds.push([id, step.uses?.split("@")[0]]);
      assert.equal(step.run?.includes("${{") ?? false, false, step.name);
      assert.equal(step.uses?.startsWith("./") ?? false, false, step.uses);
    }
  assert.deepEqual(holds, [["scan", "SonarSource/sonarqube-scan-action"]]);
  assert.equal(sonar.jobs.scan.permissions.statuses, undefined);
});

test("the status passes only when CI and the quality gate passed", () => {
  const { run } = sonar.jobs.report.steps[0];
  const env = { GH_REPO: "a/b", HEAD_SHA: "0", CONTEXT: "c", ENDED_RUN: "ci", SCAN_RUN: "scan", SONAR: "sonar" };
  const state = (ENDED, SCAN) => posted(bash(said + run, { ...env, ENDED, SCAN }));
  assert.equal(state("success", "success"), "success");
  assert.equal(state("success", "failure"), "failure");
  assert.equal(state("success", "cancelled"), "error");
  assert.equal(state("success", "skipped"), "error");
  for (const ended of ["failure", "cancelled", "timed_out", "startup_failure"])
    assert.equal(state(ended, "skipped"), "failure", ended);
});

test("an outside pull request that ends in the owner's or Dependabot's commit is never answered", () => {
  const { run } = sonar.jobs.resolve.steps[0];
  const pull = (number, more) => ({
    number,
    author_association: "CONTRIBUTOR",
    user: { login: "someone" },
    head: { sha: "abc", ref: "fix", repo: { id: 7 } },
    base: { ref: "main" },
    ...more,
  });
  const outside = pull(5);
  const resolved = (...pulls) => {
    const done = bash(`gh() { jq -r "\${@: -1}" <<< "$PULLS"; }\nGITHUB_OUTPUT="$(dirname "$0")/out"\n: > "$GITHUB_OUTPUT"\ntrap 'cat "$GITHUB_OUTPUT"' EXIT\n${run}`, {
      GH_REPO: "a/b",
      BASE: "main",
      HEAD_SHA: "abc",
      HEAD_REF: "fix",
      HEAD_REPO: "7",
      PULLS: JSON.stringify(pulls),
    });
    assert.equal(done.status, 0, done.stderr);
    return /^number=(\d+)$/m.exec(done.stdout)?.[1];
  };
  const elsewhere = { base: { ref: "stacked" }, head: { sha: "abc", ref: "feat", repo: { id: 1 } } };
  assert.equal(resolved(outside), "5");
  assert.equal(resolved(outside, pull(6, { base: { ref: "stacked" } })), "5");
  assert.equal(resolved(outside, pull(6, { author_association: "OWNER", head: { ...outside.head, sha: "def" } })), "5");
  assert.equal(resolved(outside, pull(6, { author_association: "OWNER", ...elsewhere })), undefined);
  assert.equal(resolved(pull(6, { user: { login: "dependabot[bot]" }, ...elsewhere }), outside), undefined);
  assert.equal(resolved(pull(5, { base: { ref: "stacked" } })), undefined);
});

test("a path SonarCloud would never read stops the scan, and the rest is written as plain files", () => {
  const { run } = sonar.jobs.scan.steps.find((step) => step.run?.includes("git init"));
  const written = (path) =>
    bash(
      `set -e
      export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
      cd "$(dirname "$0")"
      git init --quiet -b main there
      cd there
      git config user.name a
      git config user.email a@b.c
      for one in crates/a/src/lib.rs app/a.ts packages/a/a.ts .cargo/config.toml rust-toolchain.toml sonar-project.properties "$ADDED"; do
        mkdir -p "$(dirname "$one")"
        echo x > "$one"
      done
      git add -f .
      git commit --quiet -m x
      export HEAD_SHA=$(git rev-parse HEAD) REMOTE="file://$(pwd -W 2> /dev/null || pwd)" BASE=main
      cd ..
      ( ${run}
      )
      test -f source/crates/a/src/lib.rs
      test ! -e source/sonar-project.properties`,
      { ADDED: path },
    );
  const plain = written("crates/a/src/toolchain.rs");
  assert.equal(plain.status, 0, plain.stderr);
  for (const path of [
    "crates/a/src/rust-toolchain_evil.rs",
    "crates/node_modules/a.rs",
    "app/src/node_modules/a/a.ts",
    "packages/a/.cargo/a.rs",
    "crates/a/sonar-project.properties",
  ]) {
    const stopped = written(path);
    assert.notEqual(stopped.status, 0, path);
    assert.match(stopped.stdout, /^::error::SonarCloud would never read/m, path);
    assert.ok(stopped.stdout.includes(path), path);
  }
});

test("the status waits on an outside pull request, never undoes an answer, and passes on any other", () => {
  const { run } = sonar.jobs.announce.steps[0];
  const env = { GH_REPO: "a/b", HEAD_SHA: "0", CONTEXT: "c" };
  assert.equal(posted(bash(said + run, { ...env, EXEMPT: "false" })), "pending");
  assert.equal(posted(bash(said + run, { ...env, EXEMPT: "false", ALREADY: "failure" })), undefined);
  assert.equal(posted(bash(said + run, { ...env, EXEMPT: "true", ALREADY: "pending" })), "success");
});

test("macOS is required on an outside pull request and on main, and never on the owner's", () => {
  const passed = (job, env) => bash(ci.jobs[job].steps[0].run, env).status === 0;
  const tests = {
    ...Object.fromEntries(
      ["LOOKED", "RESULT", "ON_LINUX", "ON_ANDROID", "APK", "INSTALLER", "DESKTOP"].map((one) => [one, "success"]),
    ),
    ...Object.fromEntries(["RUST", "RUST_OS", "NEWS_DATA", "LOCALES_DATA", "NEED_INSTALLER", "WINDOW"].map((one) => [one, "true"])),
  };
  const engines = { LOOKED: "success", RESULT: "success", ENGINES: "true", NATIVE: "true" };
  for (const [EVENT, OUTSIDE, required] of [
    ["pull_request", "false", false],
    ["pull_request", "true", true],
    ["push", "false", true],
  ]) {
    const who = { EVENT, OUTSIDE };
    assert.equal(passed("tests", { ...tests, ...who, ON_MAC: "skipped", ON_IOS: "success" }), !required);
    assert.equal(passed("tests", { ...tests, ...who, ON_MAC: "success", ON_IOS: "skipped" }), !required);
    assert.equal(passed("tests", { ...tests, ...who, ON_MAC: "success", ON_IOS: "success" }), true);
    assert.equal(passed("tests", { ...tests, ...who, RUST_OS: "false", ON_MAC: "skipped", ON_IOS: "success" }), true);
    assert.equal(passed("engines-summed", { ...engines, ...who, MAC: "skipped" }), !required);
    assert.equal(passed("engines-summed", { ...engines, ...who, MAC: "failure" }), false);
    assert.equal(passed("engines-summed", { ...engines, ...who, MAC: "success" }), true);
  }
});
