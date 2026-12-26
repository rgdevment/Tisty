import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const read = (...path) => readFileSync(join(...path), "utf8");
const words = (text) => text.split(/\s+/).filter(Boolean);
const after = (run, name) => words(run).filter((_, n, all) => all[n - 1] === name);

const setTo = (value) => (features) =>
  [...features.matchAll(new RegExp(`^(\\w+)\\s*=\\s*${value}\\s*$`, "gm"))].map(([, name]) => name);

export const shippedOff = setTo("false");
export const shippedOn = setTo("true");

const cratesOf = (root) =>
  [...readdirSync(join(root, "crates")).map((name) => join("crates", name)), join("app", "src-tauri")].filter((at) =>
    existsSync(join(root, at, "Cargo.toml")),
  );

const nameOf = (manifest) => /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/ms.exec(manifest)?.[1];

// A crate sees a flag only when its build script hands it over.
export const readers = (root) =>
  cratesOf(root)
    .filter((at) => existsSync(join(root, at, "build.rs")) && read(root, at, "build.rs").includes("tisty_flags::emit"))
    .map((at) => nameOf(read(root, at, "Cargo.toml")));

const valueOf = (table, key) => new RegExp(`^${key}\\s*=\\s*"([^"]+)"`, "m").exec(table)?.[1];

// Such a test may do nothing, and pass, until a variable asks for it: the step has to set what its source looks for.
export const behindFeatures = (root) =>
  cratesOf(root).flatMap((at) =>
    read(root, at, "Cargo.toml")
      .split(/^(?=\[)/m)
      .filter((table) => table.startsWith("[[test]]") && table.includes("required-features"))
      .map((table) => {
        const name = valueOf(table, "name");
        const source = read(root, at, valueOf(table, "path") ?? join("tests", `${name}.rs`));
        return { name, asks: [...source.matchAll(/env::var(?:_os)?\("(\w+)"\)/g)].map(([, one]) => one) };
      }),
  );

const matricesOf = (job) => job.strategy?.matrix?.include ?? [{}];
const filled = (text, matrix) =>
  String(text ?? "").replace(/\$\{\{\s*matrix\.(\w+)\s*\}\}/g, (_, key) => matrix[key] ?? "");

const runsWith = (workflow, flags) =>
  Object.values(workflow.jobs).flatMap((job) =>
    matricesOf(job).flatMap((matrix) =>
      job.steps
        .filter((step) => step.run)
        .filter((step) => {
          const on = filled(step.env?.TISTY_FLAGS ?? job.env?.TISTY_FLAGS, matrix).split(",");
          return flags.every((flag) => on.includes(flag));
        })
        .map((step) => ({ run: step.run.trim(), env: { ...job.env, ...step.env } })),
    ),
  );

const PLAIN = new Set(["--workspace", "--no-fail-fast", "--no-tests=pass"]);
const NAMING = new Set(["-p", "--package", "--features"]);

// Any other word may leave tests out, a bare name most of all.
const whole = (run) =>
  run.startsWith("cargo nextest run ") &&
  words(run)
    .slice(3)
    .every((word, n, all) => PLAIN.has(word) || NAMING.has(word) || NAMING.has(all[n - 1]));

export const untested = ({ workflow, flags, crates, probes }) => {
  const steps = runsWith(workflow, flags);
  const runs = steps.map((step) => step.run);
  const covered = runs.filter(whole).flatMap((run) => after(run, "-p"));
  const probed = ({ name, asks }) =>
    steps.some(
      ({ run, env }) => run.startsWith("cargo test ") && after(run, "--test").includes(name) && asks.every((one) => env[one]),
    );
  return [
    ...crates.filter((one) => !covered.includes(one)).map((one) => `every test of ${one}`),
    ...probes.filter((one) => !probed(one)).map(({ name }) => `the test ${name}, which needs a feature`),
    ...(runs.includes("pnpm exec vitest run") ? [] : ["every test of the window"]),
    ...(runs.some((run) => run.includes("pnpm exec vite build")) ? [] : ["the window's build"]),
  ];
};
