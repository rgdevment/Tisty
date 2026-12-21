import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { covered, ranInNode, together } from "./coverage.mjs";
import { filesIn } from "./reading.mjs";

/** The tests every plugin has, each in its folder of tests/. */
export const KINDS = ["unit", "integration", "e2e"];
/** How much of its own code they have to run, by lines. */
export const LEAST = 80;
const LONGEST_TEST_MS = 60_000;
const TEST = /\.test\.[cm]?[jt]s$/;

export const testsIn = (folder, kind) =>
  existsSync(join(folder, "tests", kind)) ? filesIn(join(folder, "tests", kind)).filter((one) => TEST.test(one)).map((one) => `tests/${kind}/${one}`) : [];

/** Runs each kind of test on Node's own runner, whatever package.json says, and gives what they did. */
export function tested(folder) {
  const room = join(folder, "node_modules", ".tisty", "tests");
  rmSync(room, { recursive: true, force: true });
  const failed = [];
  const node = new Map();
  for (const kind of KINDS) {
    const { NODE_TEST_CONTEXT: _, ...env } = process.env;
    const said = spawnSync(process.execPath, ["--test", `--test-timeout=${LONGEST_TEST_MS}`, ...testsIn(folder, kind)], {
      cwd: folder,
      stdio: "inherit",
      env: { ...env, NODE_V8_COVERAGE: join(room, kind), TISTY_SEEN: join(room, "seen") },
    });
    if (said.status !== 0) failed.push(`tests/${kind}/ failed`);
    node.set(kind, ranInNode(folder, join(room, kind)));
  }
  const at = join(room, "seen");
  const seen = existsSync(at) ? readdirSync(at).map((one) => JSON.parse(readFileSync(join(at, one), "utf8"))) : [];
  return { failed, node, seen };
}

/** What each kind has to do to be one: a test that touches nothing of the plugin is none. */
export function idle({ node, seen }) {
  const opens = (kind) => seen.some((one) => one.test.startsWith(`tests/${kind}/`) && one.opened.length > 0);
  return [
    ...(node.get("unit").size > 0 ? [] : ["tests/unit/ runs nothing of src/"]),
    ...["integration", "e2e"].filter((kind) => !opens(kind)).map((kind) => `tests/${kind}/ opens no page of the plugin in the simulated Tisty`),
  ];
}

/** Each call of the package that tests/integration/ does not see both answered and denied. */
export function oneWay(calls, methods, seen) {
  const heard = seen.filter((one) => one.test.startsWith("tests/integration/")).flatMap((one) => one.calls);
  const did = (method, refused) => heard.some((one) => one.method === method && one.refused === refused);
  return [...calls].sort().flatMap((method) => [
    ...(did(method, null) ? [] : [`tests/integration/ never has ${method} answered`]),
    ...(did(method, "denied") ? [] : [`tests/integration/ never has ${method} denied: open the plugin without ${methods[method].join(" and ")}`]),
  ]);
}

/** Whether they run enough of src/. What could not be measured is never told as enough. */
export function thin(folder, built, maps, { node, seen }) {
  if (maps.size === 0) return { wrong: ["the build leaves no source map when TISTY_MAPS is set, so nothing can be measured: see build.mjs in Tisty's template"] };
  const scripts = seen.flatMap((one) => one.scripts);
  if (scripts.length === 0) return { wrong: ["no page of the plugin could be measured in the browser"] };
  const inNode = new Map();
  for (const one of node.values()) for (const [name, runs] of one) inNode.set(name, [...(inNode.get(name) ?? []), ...runs]);
  const files = covered(folder, built, maps, scripts, inNode);
  const lines = files.reduce((sum, one) => sum + one.lines, 0);
  if (lines === 0) return { wrong: ["the source maps of the build name nothing of src/, so nothing can be measured"] };
  const left = files.reduce((sum, one) => sum + one.left.length, 0);
  const told = [
    `${Math.floor((100 * (lines - left)) / lines)} % of the ${lines} lines of src/ that go in the package`,
    ...files.filter((one) => one.left.length > 0).map((one) => `${one.name} never runs ${together(one.left)}`),
  ];
  return { wrong: 100 * (lines - left) < LEAST * lines ? [`its tests run under ${LEAST} % of its code`] : [], told };
}
