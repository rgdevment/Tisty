import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "js-yaml";
import { behindFeatures, readers, shippedOff, shippedOn, untested } from "./flags-tested.mjs";

const root = fileURLToPath(new URL("..", import.meta.url));
const features = readFileSync(new URL("../features.toml", import.meta.url), "utf8");
const flags = shippedOff(features);
const workflow = load(readFileSync(new URL("../.github/workflows/ci.yml", import.meta.url), "utf8"));
const crates = readers(root);
const probes = behindFeatures(root);

test("CI runs every test there is behind a flag that ships off", () => {
  assert.deepEqual(untested({ workflow, flags, crates, probes }), []);
});

test("CI runs every test there is without each flag that ships on", () => {
  for (const one of shippedOn(features))
    assert.deepEqual(untested({ workflow, flags: [`-${one}`], crates, probes: [] }), [], one);
});

test("the crates that read the flags, and the flags that ship off, are found", () => {
  assert.ok(crates.includes("tisty-gui") && crates.includes("tisty-core"), crates.join(" "));
  assert.ok(flags.length > 0);
  assert.deepEqual(shippedOff("one = false\n# two = false\nthree = true\nfour=false\n"), ["one", "four"]);
  assert.deepEqual(shippedOn("one = false\n# two = true\nthree = true\nfour=true\n"), ["three", "four"]);
});

const running = (steps, job = {}) => ({ jobs: { one: { ...job, steps } } });
const env = { TISTY_FLAGS: "relay,plugins" };
const asked = { flags: ["relay", "plugins"], crates: ["core"], probes: [{ name: "probe", asks: ["PROBE"] }] };
const whole = [
  { run: "cargo nextest run -p core --no-fail-fast", env },
  { run: "cargo test -p gui --test probe", env: { ...env, PROBE: 1 } },
  { run: "pnpm exec tsc && pnpm exec vite build", env },
  { run: "pnpm exec vitest run", env },
];

test("nothing is missing when each runs whole with every flag on", () => {
  assert.deepEqual(untested({ ...asked, workflow: running(whole) }), []);
});

test("a crate run by names, with a flag less or not at all is missing", () => {
  const other = whole.slice(1);
  const missing = ["every test of core"];
  for (const step of [
    { run: "cargo nextest run -p core -E 'test(/^plugin_/)'", env },
    { run: "cargo nextest run -p core plugin_", env },
    { run: "cargo nextest run -p core -- --skip slow", env },
    { run: "cargo nextest run -p core --partition count:1/2", env },
    { run: "cargo nextest run -p core", env: { TISTY_FLAGS: "relay" } },
    { run: "cargo nextest run -p corebis", env },
    { run: "cargo clippy -p core", env },
  ])
    assert.deepEqual(untested({ ...asked, workflow: running([step, ...other]) }), missing, step.run);
});

test("a test that waits for a variable is missing until the step sets it", () => {
  const silent = whole.map((step) => (step.run.includes("--test") ? { ...step, env } : step));
  assert.deepEqual(untested({ ...asked, workflow: running(silent) }), ["the test probe, which needs a feature"]);
  assert.deepEqual(probes, [{ name: "isolation_macos", asks: ["TISTY_ISOLATION_PROBE"] }]);
});

test("the flags of a matrix count for the job that takes them", () => {
  const job = { env: { TISTY_FLAGS: "${{ matrix.flags }}" } };
  const steps = whole.map(({ run, env: { TISTY_FLAGS: _, ...env } }) => ({ run, env }));
  const taking = (on) => running(steps, { ...job, strategy: { matrix: { include: [{ flags: "-other" }, { flags: on }] } } });
  assert.deepEqual(untested({ ...asked, workflow: taking("relay,plugins") }), []);
  assert.equal(untested({ ...asked, workflow: taking("relay") }).length, 4);
});
