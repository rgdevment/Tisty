// What compare.ps1 left, build against build in one word each: node compare.mjs <results> [the build to hold them to].
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { lines, middle, p95 } from "./report.mjs";

// The least the screen of the test machine tells apart, and what its disk and its memory move by on their own.
const SCREEN = { least: 31, share: 0.05 };
const DISK = { least: 10, share: 0 };
const MEMORY = { least: 10, share: 0.05 };
export const ENOUGH = 8;
const DRAWS = 4000;

const drawn = (view) => (row, counts) => ({ value: row.open.done, still: row.open.still, nodes: counts[view]?.nodes });
const view = (id, name, counted = false) => ({ name, counted, unit: "ms", from: "views.jsonl", only: (row) => row.view === id, value: drawn(id), of: middle, noise: SCREEN });
const withDiagrams = (many) => `${many} diagram${many === 1 ? "" : "s"}`;
// One whose last words were not reached weighs less for it.
const diagrams = (many, name, from, weight) => ({
  name: `memory with ${withDiagrams(many)}, ${name}`,
  unit: "MB",
  from,
  only: (row) => row.many === many,
  value: (row) => ({ value: row.whole ? weight(row) : -1 }),
  of: middle,
  noise: MEMORY,
});
const weights = [
  ["at its most", "diagrams.jsonl", (row) => Math.max(row.openedMost, row.readMost)],
  ["at its most with the pointer over them", "over.jsonl", (row) => row.most],
  ["at rest once open", "over.jsonl", (row) => row.settled.private],
  ["at rest once read", "diagrams.jsonl", (row) => row.read.private],
];
// To what there is to read, as a background that goes on fading behind it keeps nobody waiting.
const opens = (many) => ({
  name: `opening a document with ${withDiagrams(many)}`,
  unit: "ms",
  from: "opens.jsonl",
  only: (row) => row.many === many,
  value: (row) => ({ value: row.whole ? row.open.legible : -1 }),
  of: middle,
  noise: SCREEN,
});
const keys = (size, field, name, noise) => ({
  name,
  unit: "ms",
  from: "saves.jsonl",
  only: (row) => row.size === size,
  value: (row) => (row[field] ?? []).map((value) => ({ value })),
  of: p95,
  noise,
});

export const METRICS = [
  { name: "cold start", unit: "ms", from: "cold.jsonl", value: (row) => ({ value: row.start.done }), of: middle, noise: SCREEN },
  { name: "warm start", unit: "ms", from: "warm.jsonl", value: (row) => ({ value: row.start.done }), of: middle, noise: SCREEN },
  { name: "memory once open", unit: "MB", from: "views.jsonl", value: (row) => ({ value: row.rest.private }), of: middle, noise: MEMORY },
  ...weights.flatMap((one) => [1, 10, 40].map((many) => diagrams(many, ...one))),
  ...[1, 10, 40].map(opens),
  view("diario", "opening the Diary"),
  view("ideas", "opening Ideas"),
  view("cerebro", "opening the brain view", true),
  view("agents", "opening AGENTS"),
  keys("small", "typed", "p95 from a key to the screen, short document", SCREEN),
  keys("big", "typed", "p95 from a key to the screen, long document", SCREEN),
  keys("small", "took", "p95 to save, short document", DISK),
  keys("big", "took", "p95 to save, long document", DISK),
];

// The same draws every time, so the same measures always get the same word.
const dice = () => {
  let seed = 0x7157_6a06;
  return (below) => {
    seed = (seed + 0x6d2b79f5) | 0;
    let mixed = Math.imul(seed ^ (seed >>> 15), seed | 1);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61)) ^ mixed;
    return Math.floor((((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32) * below);
  };
};

// Rounds are drawn whole and in pairs: what one build and the other did minutes apart, on the same machine.
export function apart(pairs, of) {
  const difference = (some) => of(some.flatMap(([, now]) => now)) - of(some.flatMap(([was]) => was));
  const paired = (some) => middle(some.map(([was, now]) => middle(now) - middle(was)));
  const told = of === middle ? paired : difference;
  const roll = dice();
  const all = Array.from({ length: DRAWS }, () => told(pairs.map(() => pairs[roll(pairs.length)]))).sort((a, b) => a - b);
  return { change: told(pairs), low: all[Math.floor(DRAWS * 0.005)], high: all[Math.ceil(DRAWS * 0.995) - 1] };
}

const roundsOf = (folder, metric) => {
  const counts = existsSync(join(folder, "counts.json")) ? JSON.parse(readFileSync(join(folder, "counts.json"), "utf8")) : {};
  const rounds = new Map();
  for (const row of lines(folder, metric.from)) {
    if (row.round === 0 || !(metric.only?.(row) ?? true)) continue;
    rounds.set(row.round, [...(rounds.get(row.round) ?? []), ...[metric.value(row, counts)].flat()]);
  }
  return rounds;
};

const unmeasured = (why) => ({ word: "not measured", why });

export function judged(was, now, metric) {
  const [before, after] = [roundsOf(was, metric), roundsOf(now, metric)];
  const all = [...before.values(), ...after.values()].flat();
  if (before.size === 0 || after.size === 0) return unmeasured("no runs of it");
  const lost = all.filter(({ value }) => !Number.isFinite(value) || value < 0).length;
  if (lost > 0) return unmeasured(`${lost} of its runs never came`);
  const shared = [...before.keys()].filter((round) => after.has(round) && before.get(round).length > 0 && after.get(round).length > 0);
  if (shared.length < ENOUGH) return unmeasured(`${shared.length} rounds in common, and it takes ${ENOUGH}`);
  const moving = (rounds) => middle([...rounds.values()].flat().map(({ still }) => (still === false ? 1 : 0)));
  if (moving(before) !== moving(after)) return unmeasured("one kept moving and the other stopped, which are timed by two rules");
  // A view that draws fewer nodes is not a faster one: each is told as if it drew those of the first.
  const nodes = [before, after].map((rounds) => [...rounds.values()][0][0].nodes);
  if (!nodes[0] !== !nodes[1]) return unmeasured("only one of them says how many nodes it drew");
  if (metric.counted && !nodes[0]) return unmeasured("none of them says how many nodes it drew");
  const scale = nodes[0] ? nodes[0] / nodes[1] : 1;
  const pairs = shared.map((round) => [before.get(round).map(({ value }) => value), after.get(round).map(({ value }) => value * scale)]);
  const base = metric.of(pairs.flatMap(([one]) => one));
  const noise = Math.max(metric.noise.least, metric.noise.share * base);
  const { change, low, high } = apart(pairs, metric.of);
  const told = { base, now: base + change, change, low, high, noise };
  if (high < -noise) return { word: "better", ...told };
  if (high <= noise) return { word: "same", ...told };
  if (low > noise) return { word: "worse", ...told };
  return { ...unmeasured("the runs do not settle it: more rounds"), ...told };
}

export function compared(room, base) {
  const builds = readdirSync(room, { withFileTypes: true }).filter((one) => one.isDirectory()).map((one) => one.name).sort();
  if (!builds.includes(base)) throw new Error(`no results of ${base} in ${room}`);
  const others = builds.filter((one) => one !== base);
  if (others.length === 0) throw new Error(`nothing in ${room} to hold to ${base}`);
  return METRICS.map((metric) => ({ metric, builds: others.map((build) => ({ build, ...judged(join(room, base), join(room, build), metric) })) }));
}

if (process.argv[1] && basename(process.argv[1]) === basename(fileURLToPath(import.meta.url))) {
  const [room, base = "release"] = process.argv.slice(2);
  if (!room) {
    console.error("node compare.mjs <results> [the build to hold them to]");
    process.exit(2);
  }
  const all = compared(room, base);
  for (const { metric, builds } of all) {
    const said = builds.map(({ build, word, why, noise }) => `${build}: ${word}${why ? ` (${why})` : ""}${noise ? ` ±${noise.toFixed(0)} ${metric.unit}` : ""}`);
    console.log(`${metric.name} — ${said.join(" · ")}`);
  }
  process.exitCode = all.some(({ builds }) => builds.some(({ word }) => word !== "better" && word !== "same")) ? 1 : 0;
}
