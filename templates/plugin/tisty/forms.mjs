import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ownOf, tied } from "./coverage.mjs";

const TAG = /<form(?=[\s/>])|<(?:button|input)\b[^>]*\stype\s*=\s*["']?submit\b/gi;
const COMMENT = /<!--[\s\S]*?-->/g;
// Only those that start a line: inside a line it may be the words of a string.
const REMARK = /^[ \t]*(?:\/\*[\s\S]*?\*\/|\/\/.*$)/gm;
const MADE = /\bcreateElement(?:NS)?\(\s*(?:[^(),]+,\s*)?(["'`])form\1/g;
const MARKUP = /<form(?=[\s/>])/gi;
// What a tag becomes once compiled, which any call may look like: the line it came from tells.
const CALLED = /[\w$)]\(\s*(["'`])form\1\s*,\s*(?:\{|null\b|void 0\b)/g;
const WRITTEN = /<form\b|\b(?:h|jsxs?|jsxDEV|createElement)\(/;

const lineAt = (text, at) => text.slice(0, at).split("\n").length - 1;

const without = (text, comments) => text.replace(comments, (one) => one.replace(/[^\n]/g, " "));

const inFile = (folder, name) => {
  const shown = without(readFileSync(join(folder, name), "utf8"), COMMENT);
  return [...shown.matchAll(TAG)].map(({ index }) => ({ name, line: lineAt(shown, index) + 1 }));
};

// The build moves the lines of a page: they are its author's when the page they wrote holds the same forms.
function inPage(folder, page) {
  const shipped = inFile(folder, `package/${page}`);
  const written = existsSync(join(folder, "src", page)) ? inFile(folder, `src/${page}`) : [];
  return written.length === shipped.length ? written : shipped;
}

function inCode(folder, built, path, map) {
  const code = without(readFileSync(join(built, path), "utf8"), REMARK);
  const found = (what, written) => [...code.matchAll(what)].map(({ index }) => ({ index, written }));
  const hits = [
    ...found(MADE, () => true),
    // Words that only name the tag never close it.
    ...found(MARKUP, (lines) => lines.some((one) => /<\/form/i.test(one))),
    ...found(CALLED, (lines, line) => WRITTEN.test(lines[line] ?? "")),
  ];
  if (hits.length === 0) return [];
  const own = ownOf(folder, built, path, map);
  const pieces = tied(map.mappings);
  return hits.flatMap(({ index, written }) => {
    const line = lineAt(code, index);
    const column = index - (code.lastIndexOf("\n", index - 1) + 1);
    const from = pieces.findLast((one) => one.builtLine < line || (one.builtLine === line && one.builtColumn <= column + 1));
    const name = from && own[from.source];
    if (!name) return [];
    const lines = readFileSync(join(folder, name), "utf8").split("\n");
    if (!written(lines, from.line)) return [];
    // A text of several lines has its place only where it starts, and keeps its lines.
    const inside = from.line + line - from.builtLine;
    return [{ name, line: (/<form/i.test(lines[inside] ?? "") ? inside : from.line) + 1 }];
  });
}

/// Where the plugin's own pages and code make a form. One a library makes is not told, as no one here could change it.
export function formsIn(folder, built, pages, maps) {
  const all = [
    ...pages.flatMap((page) => inPage(folder, page)),
    ...[...maps].flatMap(([path, map]) => inCode(folder, built, path, map)),
  ];
  return [...new Set(all.map(({ name, line }) => `${name}:${line}`))].sort();
}

export const dead = (places) =>
  places.length === 0
    ? []
    : [
        `a form does nothing in Tisty: no button sends it, nor Enter, and its submit event never comes. Give the button type="button", and do the work on its click and on Enter: ${places.join(", ")}`,
      ];
