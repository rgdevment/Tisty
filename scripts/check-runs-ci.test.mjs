import assert from "node:assert/strict";
import { test } from "node:test";
import { missingFromCheck } from "./check-runs-ci.mjs";

const window = (steps, folder = "app") => ({
  jobs: { window: { defaults: { run: { "working-directory": folder } }, steps } },
});

test("a step CI runs and the check does not is named with its folder", () => {
  const ci = window([{ run: "pnpm run lint" }, { name: "The budget", run: "node scripts/light-viewer.mjs" }]);
  const local = [["the window is linted", "pnpm", ["run", "lint"], "app"]];
  assert.deepEqual(missingFromCheck(ci, local), ["app: node scripts/light-viewer.mjs"]);
});

test("the same command in another folder is another step", () => {
  const ci = window([{ run: "pnpm --filter tisty-light-viewer test" }]);
  const local = [["the light viewer's tests pass", "pnpm", ["--filter", "tisty-light-viewer", "test"]]];
  assert.deepEqual(missingFromCheck(ci, local), ["app: pnpm --filter tisty-light-viewer test"]);
});

test("a step's own folder wins over the job's", () => {
  const ci = window([{ run: "pnpm run lint:md", "working-directory": "." }]);
  const local = [["the documents are linted", "pnpm", ["run", "lint:md"]]];
  assert.deepEqual(missingFromCheck(ci, local), []);
});

test("installing is left to CI, and steps that only use an action are passed over", () => {
  const ci = window([{ uses: "actions/checkout@v7" }, { run: "pnpm install --frozen-lockfile", "working-directory": "." }, { run: "pnpm run build" }]);
  const local = [["the window builds", "pnpm", ["run", "build"], "app"]];
  assert.deepEqual(missingFromCheck(ci, local), []);
});

test("a job without a default folder runs at the root", () => {
  const ci = { jobs: { window: { steps: [{ run: "pnpm run build" }] } } };
  assert.deepEqual(missingFromCheck(ci, [["the window builds", "pnpm", ["run", "build"], "app"]]), [".: pnpm run build"]);
});

test("a workflow without the job, or with nothing to compare, stops the check", () => {
  assert.throws(() => missingFromCheck({ jobs: {} }, []), /no job window/);
  assert.throws(() => missingFromCheck(window([{ run: "pnpm install --frozen-lockfile" }]), []), /no longer knows/);
});
