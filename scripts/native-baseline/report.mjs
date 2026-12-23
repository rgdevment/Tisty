// The lines measure.ps1 left, as one table of medians and p95: node report.mjs <folder> [folder to compare with].
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const lines = (folder, name) => {
  const file = join(folder, name);
  if (!existsSync(file)) return [];
  return readFileSync(file, "utf8")
    .split("\n")
    .filter((line) => line.trim())
    .map((line) => JSON.parse(line));
};

export const middle = (all) => {
  const sorted = [...all].sort((a, b) => a - b);
  const half = sorted.length >> 1;
  if (!sorted.length) return Number.NaN;
  return sorted.length % 2 ? sorted[half] : (sorted[half - 1] + sorted[half]) / 2;
};

// The nearest rank, as crates/tisty-gauge counts it: with fewer than 20 samples it is the worst of them.
export const p95 = (all) => {
  const sorted = [...all].sort((a, b) => a - b);
  return sorted.length ? sorted[Math.ceil(sorted.length * 0.95) - 1] : Number.NaN;
};

// Round 0 only warms up. A time of -1 is something that never came, and it is said, never averaged.
const counted = (rows) => rows.filter((row) => row.round > 0);

export const gathered = (folder) => {
  const out = [];
  const add = (group, name, unit, values, moving) => {
    const good = values.filter((one) => Number.isFinite(one) && one >= 0);
    out.push({ group, name, unit, runs: good.length, lost: values.length - good.length, median: middle(good), p95: p95(good), least: Math.min(...good), most: Math.max(...good), moving });
  };
  const views = counted(lines(folder, "views.jsonl"));
  const counts = existsSync(join(folder, "counts.json")) ? JSON.parse(readFileSync(join(folder, "counts.json"), "utf8")) : {};
  for (const kind of ["cold", "warm"]) {
    const starts = counted(lines(folder, `${kind}.jsonl`));
    if (!starts.length) continue;
    add("start", `${kind}: window`, "ms", starts.map((row) => row.window));
    add("start", `${kind}: drawn`, "ms", starts.map((row) => row.start.done));
  }
  if (views.length) {
    add("rest", "cpu", "% of a core", views.map((row) => row.restCpu));
    add("rest", "working set", "MB", views.map((row) => row.rest.workingSet));
    add("rest", "private", "MB", views.map((row) => row.rest.private));
    add("rest", "processes", "", views.map((row) => row.rest.processes));
  }
  for (const id of [...new Set(views.map((row) => row.view))].sort()) {
    const mine = views.filter((row) => row.view === id);
    add(id, "open: first change", "ms", mine.map((row) => row.open.first));
    add(id, "open: drawn", "ms", mine.map((row) => row.open.done), mine.filter((row) => !row.open.still).length / mine.length);
    add(id, "working set", "MB", mine.map((row) => row.opened.workingSet));
    add(id, "working set over rest", "MB", mine.map((row) => Math.max(0, row.opened.workingSet - row.rest.workingSet)));
    add(id, "private", "MB", mine.map((row) => row.opened.private));
    add(id, "cpu while open", "% of a core", mine.map((row) => row.viewCpu));
    add(id, "processes", "", mine.map((row) => row.opened.processes));
    // Two passes that draw another number of nodes are only alike node by node.
    const nodes = counts[id]?.nodes;
    if (!nodes) continue;
    add(id, "nodes drawn", "", [nodes]);
    add(id, "open: drawn, per node", "ms", mine.filter((row) => row.open.done >= 0).map((row) => row.open.done / nodes));
    add(id, "private over rest, per node", "KB", mine.map((row) => (Math.max(0, row.opened.private - row.rest.private) * 1024) / nodes));
    add(id, "cpu while open, per node", "% of a core", mine.map((row) => row.viewCpu / nodes));
  }
  const saves = counted(lines(folder, "saves.jsonl"));
  for (const size of [...new Set(saves.map((row) => row.size))].sort().reverse())
    add("save", `${size} document`, "ms", saves.filter((row) => row.size === size).flatMap((row) => row.took));
  const mcp = counted(lines(folder, "mcp.jsonl"));
  if (mcp.length) {
    add("mcp", "server opened", "ms", mcp.map((row) => row.opened));
    add("mcp", "tools/list", "ms", mcp.map((row) => row.tools));
    const calls = mcp.flatMap((row) => row.calls);
    for (const id of [...new Set(calls.map((one) => one.id))]) {
      const mine = calls.filter((one) => one.id === id);
      add("mcp", id, "ms", mine.filter((one) => !one.refused).map((one) => one.took));
      out.at(-1).lost += mine.filter((one) => one.refused).length;
    }
  }
  const pulses = counted(["cold", "warm", "views", "saves", "mcp"].flatMap((name) => lines(folder, `${name}.jsonl`))).map((row) => row.pulse);
  if (pulses.length) add("machine", "pulse", "ms", pulses);
  const disk = counted(lines(folder, "cold.jsonl")).map((row) => row.disk);
  if (disk.length) add("machine", "disk before a cold start", "ms", disk);
  if (views.length) add("machine", "time between frames", "ms", views.map((row) => row.open.step));
  return out;
};

const said = (value) => (Number.isFinite(value) ? (value >= 100 ? value.toFixed(0) : value >= 10 ? value.toFixed(1) : value.toFixed(2)) : "—");

export const table = (rows, before) => {
  const was = new Map((before ?? []).map((row) => [`${row.group}/${row.name}`, row]));
  const head = ["What", "Metric", "Median", "p95", "Range", "Runs", ...(before ? ["Median before", "Change"] : [])];
  const body = rows.map((row) => {
    const old = was.get(`${row.group}/${row.name}`);
    const change = old && old.median ? `${(((row.median - old.median) / old.median) * 100).toFixed(1)} %` : "—";
    const unit = row.unit ? ` (${row.unit})` : "";
    const runs = row.lost ? `${row.runs} (${row.lost} lost)` : `${row.runs}`;
    // Probe.cs holds a view that stops to its pixels and one that keeps moving to its colours: two rules are not one measure.
    const rules = old && Math.round(old.moving ?? 0) !== Math.round(row.moving ?? 0) ? " (one kept moving and the other stopped: not the same rule)" : "";
    return [row.group, `${row.name}${unit}${row.moving >= 0.5 ? ", still moving" : ""}`, said(row.median), said(row.p95), `${said(row.least)}–${said(row.most)}`, runs, ...(before ? [old ? said(old.median) : "—", change + rules] : [])];
  });
  return [head, head.map(() => ":--"), ...body].map((cells) => `| ${cells.join(" | ")} |`).join("\n");
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [now, before] = process.argv.slice(2);
  if (!now) {
    console.error("node report.mjs <folder> [folder to compare with]");
    process.exit(1);
  }
  const rows = gathered(now);
  if (!rows.length) {
    console.error(`no measures in ${now}`);
    process.exit(1);
  }
  console.log(table(rows, before && gathered(before)));
}
