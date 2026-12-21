import { existsSync, readdirSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { filesIn } from "./reading.mjs";

const DIGITS = new Map([..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"].map((one, at) => [one, at]));

/** Each place of the built code that a source map ties to one of the source: lines and columns from 0. */
export function tied(mappings) {
  const all = [];
  let [source, line, column] = [0, 0, 0];
  for (const [builtLine, segments] of mappings.split(";").entries()) {
    let builtColumn = 0;
    for (const segment of segments.split(",")) {
      const fields = [];
      let [value, shift] = [0, 0];
      for (const one of segment) {
        const digit = DIGITS.get(one);
        value += (digit & 31) << shift;
        if (digit & 32) shift += 5;
        else {
          fields.push(value & 1 ? -(value >> 1) : value >> 1);
          [value, shift] = [0, 0];
        }
      }
      if (fields.length === 0) continue;
      builtColumn += fields[0];
      if (fields.length < 4) continue;
      source += fields[1];
      line += fields[2];
      column += fields[3];
      all.push({ builtLine, builtColumn, source, line, column });
    }
  }
  return all;
}

/** What ran of a code, letter by letter: V8 tells ranges one inside another, and the inner one is right. */
export function ran(length, functions) {
  const letters = new Uint8Array(length);
  const ranges = functions.flatMap((one) => one.ranges);
  ranges.sort((one, other) => other.endOffset - other.startOffset - (one.endOffset - one.startOffset));
  for (const { startOffset, endOffset, count } of ranges) letters.fill(count > 0 ? 1 : 0, startOffset, endOffset);
  return letters;
}

const startsOf = (code) => {
  const starts = [0];
  for (let at = code.indexOf("\n"); at >= 0; at = code.indexOf("\n", at + 1)) starts.push(at + 1);
  return starts;
};

/** Takes out of the package the maps its build left only to be measured: what the package ships stays. */
export function mapsOf(built) {
  const maps = new Map();
  for (const name of filesIn(built).filter((one) => /\.m?js\.map$/.test(one))) {
    const code = join(built, name.slice(0, -4));
    maps.set(name.slice(0, -4), JSON.parse(readFileSync(join(built, name), "utf8")));
    if (!existsSync(code) || !/\/\/# sourceMappingURL=/.test(readFileSync(code, "utf8"))) rmSync(join(built, name));
  }
  return maps;
}

/**
 * How much of src/ the tests ran: of each line that ends up in the package, whether any of it did, in the browser or in
 * Node. Libraries and what the build adds do not count.
 */
export function covered(folder, built, maps, scripts, node) {
  const files = new Map();
  const inBrowser = new Map();
  for (const { path, functions } of scripts) inBrowser.set(path, [...(inBrowser.get(path) ?? []), functions]);
  for (const [path, map] of maps) {
    const code = readFileSync(join(built, path), "utf8");
    const starts = startsOf(code);
    const runs = (inBrowser.get(path) ?? []).map((one) => ran(code.length, one));
    const names = map.sources.map((one) => {
      // What a build makes up under src/ is no code of the plugin's, and one asked for with a ?query is the file itself.
      const at = relative(folder, resolve(built, dirname(path), map.sourceRoot ?? "", one.replace(/\?.*$/s, ""))).replaceAll("\\", "/");
      return at.startsWith("src/") && !at.includes("node_modules/") && existsSync(join(folder, at)) ? at : null;
    });
    for (const { builtLine, builtColumn, source, line, column } of tied(map.mappings)) {
      const name = names[source];
      if (!name) continue;
      if (!files.has(name)) files.set(name, { lines: new Map(), ...inNode(folder, name, node) });
      const file = files.get(name);
      const there = starts[builtLine] + builtColumn;
      const here = file.starts[line] + column;
      const did = runs.some((one) => one[there] === 1) || file.runs.some((one) => one[here] === 1);
      file.lines.set(line + 1, file.lines.get(line + 1) || did);
    }
  }
  return [...files]
    .map(([name, { lines }]) => {
      const left = [...lines].filter(([, did]) => !did).map(([line]) => line);
      return { name, lines: lines.size, left: left.sort((one, other) => one - other) };
    })
    .sort((one, other) => (one.name < other.name ? -1 : 1));
}

// Node strips the types and leaves blanks in their place, so each letter is where it was written.
function inNode(folder, name, node) {
  const code = readFileSync(join(folder, name), "utf8");
  return { starts: startsOf(code), runs: (node.get(name) ?? []).map((one) => ran(code.length, one)) };
}

/** What Node ran of src/, from the files it leaves in NODE_V8_COVERAGE. */
export function ranInNode(folder, seen) {
  const root = realpathSync.native(folder);
  const all = new Map();
  for (const name of existsSync(seen) ? readdirSync(seen) : []) {
    for (const { url, functions } of JSON.parse(readFileSync(join(seen, name), "utf8")).result) {
      if (!url.startsWith("file:") || !existsSync(fileURLToPath(url))) continue;
      const at = relative(root, realpathSync.native(fileURLToPath(url))).replaceAll("\\", "/");
      if (at.startsWith("src/")) all.set(at, [...(all.get(at) ?? []), functions]);
    }
  }
  return all;
}

/** Lines one after another told as one: 3-5, 9. */
export const together = (lines) =>
  lines
    .reduce((all, line) => {
      const last = all.at(-1);
      if (last && last[1] === line - 1) last[1] = line;
      else all.push([line, line]);
      return all;
    }, [])
    .map(([from, to]) => (from === to ? `${from}` : `${from}-${to}`))
    .join(", ");
