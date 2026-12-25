import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { covered, ranInNode, together } from "./coverage.mjs";
import { filesIn } from "./reading.mjs";

export const KINDS = ["unit", "integration", "e2e"];
export const LEAST = 80;
// Node 22 counts a whole file by it, and opening a browser for each test is slow on a busy computer.
const LONGEST_MS = 300_000;
const TEST = /\.test\.[cm]?[jt]s$/;

/// The tests Node leaves out without a word, since it reads no JSX.
export const leftOut = (folder) =>
  KINDS.flatMap((kind) => (existsSync(join(folder, "tests", kind)) ? filesIn(join(folder, "tests", kind)) : []).filter((one) => /\.test\.[jt]sx$/.test(one)).map((one) => `tests/${kind}/${one}`));

/// The tests in none of the three folders, which the check does not run. Another program may.
export function besideKinds(folder) {
  const beside = filesIn(join(folder, "tests")).filter((one) => /\.test\.[cm]?[jt]sx?$/.test(one) && !KINDS.includes(one.split("/")[0]));
  if (beside.length === 0) return [];
  const more = beside.length > 3 ? ` and ${beside.length - 3} more` : "";
  return [`this check does not run the tests outside ${KINDS.map((kind) => `tests/${kind}/`).join(", ")}: ${beside.slice(0, 3).join(", ")}${more}`];
}

export const testsIn = (folder, kind) =>
  existsSync(join(folder, "tests", kind)) ? filesIn(join(folder, "tests", kind)).filter((one) => TEST.test(one)).map((one) => `tests/${kind}/${one}`) : [];

export function tested(folder, longest = LONGEST_MS) {
  const room = join(folder, "node_modules", ".tisty", "tests");
  rmSync(room, { recursive: true, force: true });
  const failed = [];
  const node = new Map();
  for (const kind of KINDS) {
    const { NODE_TEST_CONTEXT: _, ...env } = process.env;
    const said = spawnSync(process.execPath, ["--test", `--test-timeout=${longest}`, ...testsIn(folder, kind)], {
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

export function idle({ node, seen }) {
  const opens = (kind) => seen.some((one) => one.test.startsWith(`tests/${kind}/`) && one.opened.length > 0);
  return [
    ...(node.get("unit").size > 0 ? [] : ["tests/unit/ runs nothing of src/"]),
    ...["integration", "e2e"].filter((kind) => !opens(kind)).map((kind) => `tests/${kind}/ opens no page of the plugin in the simulated Tisty`),
  ];
}

export function oneWay(calls, { methods, permissions }, seen) {
  const heard = seen.filter((one) => one.test.startsWith("tests/integration/")).flatMap((one) => one.calls);
  const did = (method, refused) => heard.some((one) => one.method === method && one.refused === refused);
  const askedFor = (method) => methods[method].filter((id) => permissions.some((one) => one.id === id));
  return [...calls].sort().flatMap((method) => [
    ...(did(method, null) ? [] : [`tests/integration/ never has ${method} answered`]),
    ...(methods[method].length === 0 || did(method, "denied") ? [] : [`tests/integration/ never has ${method} denied: open the plugin without ${askedFor(method).join(" and ")}`]),
  ]);
}

/// Whether the tests run enough of its code. What Tisty copied from its own, and tests where it comes from, is told and not counted.
export function thin(folder, built, maps, { node, seen }, copies = []) {
  if (maps.size === 0) return { wrong: ["the build leaves no source map when TISTY_MAPS is set, so nothing can be measured: see build.mjs in Tisty's template"] };
  const scripts = seen.flatMap((one) => one.scripts);
  if (scripts.length === 0) return { wrong: ["no page of the plugin could be measured in the browser"] };
  const inNode = new Map();
  for (const one of node.values()) for (const [name, runs] of one) inNode.set(name, [...(inNode.get(name) ?? []), ...runs]);
  const all = covered(folder, built, maps, scripts, inNode);
  const within = (one, name) => name.startsWith(`${one}/`);
  const unused = copies.filter((one) => !all.some(({ name }) => within(one, name)));
  if (unused.length > 0) return { wrong: unused.map((one) => `package.json names ${one} in tistyCopies, and nothing of it goes in the package: name a folder of src/, with no slash at the end`) };
  const files = all.filter(({ name }) => !copies.some((one) => within(one, name)));
  const lines = files.reduce((sum, one) => sum + one.lines, 0);
  if (lines === 0) return { wrong: ["the source maps of the build name nothing of src/, so nothing can be measured"] };
  const left = files.reduce((sum, one) => sum + one.left.length, 0);
  const told = [
    ...copies.map((one) => `${one}/ is a copy of Tisty's own code, tested there and left out of the count`),
    `${Math.floor((100 * (lines - left)) / lines)} % of the ${lines} lines of src/ that go in the package`,
    ...files.filter((one) => one.left.length > 0).map((one) => `${one.name} never runs ${together(one.left)}`),
  ];
  return { wrong: 100 * (lines - left) < LEAST * lines ? [`its tests run under ${LEAST} % of its code`] : [], told };
}
