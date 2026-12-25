import type { AgentDoc, SkillMeter } from "tisty-api";
import { unfronted } from "./front.ts";

interface SkillHeader {
  readonly name: string;
  readonly description: string;
}

interface SkillSplit {
  readonly head: string;
  readonly body: string;
  readonly header: SkillHeader;
}

const OPEN = /^\uFEFF?---[ \t]*$/;
const SHUT = /^(---|\.\.\.)[ \t]*$/;
const KEY_LINE = /^([A-Za-z0-9_][\w.-]*|"[^"]*"|'[^']*')[ \t]*:(?:[ \t]+(.*)|)$/;
const INDENTED = /^[ \t]/;
const LISTED = /^-(?:[ \t]|$)/;
const COMMENT = /^#/;
const bare = (line: string): string => line.replace(/\r$/, "");

interface Entry {
  readonly key: string | null;
  readonly from: number;
  readonly to: number;
}

const entriesOf = (inner: readonly string[]): Entry[] | null => {
  const out: Entry[] = [];
  let at = 0;
  while (at < inner.length) {
    const line = inner[at];
    if (line.trim() === "" || COMMENT.test(line)) {
      out.push({ key: null, from: at, to: at + 1 });
      at += 1;
      continue;
    }
    const keyed = KEY_LINE.exec(line);
    if (!keyed) return null;
    const empty = (keyed[2] ?? "").replace(/(^|[ \t])#.*$/, "").trim() === "";
    let to = at + 1;
    while (
      to < inner.length &&
      (inner[to].trim() === "" || INDENTED.test(inner[to]) || (empty && LISTED.test(inner[to])))
    )
      to += 1;
    while (to > at + 1 && inner[to - 1].trim() === "") to -= 1;
    out.push({ key: keyed[1].replace(/^(["'])(.*)\1$/, "$2"), from: at, to });
    at = to;
  }
  return out;
};

const entryOf = (entries: readonly Entry[], key: string): Entry | undefined =>
  entries.find((one) => one.key?.toLowerCase() === key);

const dedented = (lines: readonly string[]): string[] => {
  const cut = Math.min(
    ...lines.filter((one) => one.trim() !== "").map((one) => one.length - one.trimStart().length),
  );
  return lines.map((one) => (one.trim() === "" ? "" : one.slice(Number.isFinite(cut) ? cut : 0)));
};

const quoted = (said: string, quote: "'" | '"'): string | null => {
  if (quote === "'") {
    const shut = /^'((?:[^']|'')*)'[ \t]*(?:#.*)?$/.exec(said);
    return shut ? shut[1].split("''").join("'") : null;
  }
  const shut = /^("(?:[^"\\]|\\.)*")[ \t]*(?:#.*)?$/.exec(said);
  if (!shut) return null;
  try {
    return JSON.parse(shut[1]) as string;
  } catch {
    return shut[1].slice(1, -1);
  }
};

// YAML reads `a: b` inside a plain value as a second mapping, cuts it at ` #` and refuses its reserved marks.
const plain = (said: string): string | null => {
  const flat = said.trim();
  if (/(^|[ \t])#/.test(flat) || /^[@`%*[{,]/.test(flat) || /:([ \t]|$)/.test(flat)) return null;
  return flat;
};

const entryValue = (inner: readonly string[], entry: Entry): string | null => {
  const first = KEY_LINE.exec(inner[entry.from])?.[2]?.trim() ?? "";
  const more = inner.slice(entry.from + 1, entry.to);
  const block = /^([|>])[+-]?\d?[+-]?[ \t]*(?:#.*)?$/.exec(first);
  if (block) {
    const lines = dedented(more);
    const said = block[1] === "|" ? lines.join("\n") : lines.map((one) => one.trim()).join(" ");
    return said.trim();
  }
  if (first === "" && more.some((one) => LISTED.test(one.trimStart()))) return null;
  const joined = [first, ...more.map((one) => one.trim())].filter(Boolean).join(" ");
  if (joined.startsWith("'")) return quoted(joined, "'");
  if (joined.startsWith('"')) return quoted(joined, '"');
  return plain(joined);
};

const SKILL_FILE = /(^|\/)SKILL\.md$/i;

const split = (words: string): SkillSplit | null => {
  const lines = words.split("\n");
  if (!OPEN.test(bare(lines[0] ?? ""))) return null;
  const shut = lines.findIndex((one, at) => at > 0 && SHUT.test(bare(one)));
  if (shut < 0) return null;
  const inner = lines.slice(1, shut).map(bare);
  const entries = inner.some((one) => one.startsWith("\t")) ? null : entriesOf(inner);
  if (!entries) return null;
  const keys = entries.flatMap((one) => (one.key === null ? [] : [one.key.toLowerCase()]));
  if (new Set(keys).size !== keys.length) return null;
  const said = (key: string) => {
    const entry = entryOf(entries, key);
    return entry ? entryValue(inner, entry)?.trim() : null;
  };
  const name = said("name");
  const description = said("description");
  if (!name || !description) return null;
  return {
    head: lines.slice(0, shut + 1).join("\n"),
    body: lines.slice(shut + 1).join("\n"),
    header: { name, description },
  };
};

export const skillOf = (doc: AgentDoc, body: string | null): SkillSplit | null =>
  body !== null && doc.kind === "skill" && SKILL_FILE.test(doc.name)
    ? split(unfronted(body))
    : null;

const ABOUT_MOST = 1024;
const BODY_MOST = 500;
const PERSON_ONLY = /^disable-model-invocation[ \t]*:[ \t]*["']?true["']?[ \t]*(?:#.*)?$/im;

const countLines = (text: string): number =>
  text === "" ? 0 : text.replace(/\r?\n$/, "").split(/\r?\n/).length;

export const folderOf = (doc: AgentDoc): string => doc.name.split("/")[0];

const neverChosen = (meter: SkillMeter, head: string): boolean =>
  meter.byPerson > 0 &&
  meter.byAgent === 0 &&
  meter.unseenIn.length === 0 &&
  !PERSON_ONLY.test(head);

/** What keeps a skill from being chosen or read as it should. */
export type Fault =
  | { readonly kind: "folder"; readonly folder: string }
  | { readonly kind: "long" | "body"; readonly many: number }
  | { readonly kind: "never-chosen" };

export function faultsOf(doc: AgentDoc, body: string | null, meter?: SkillMeter): Fault[] {
  const skill = skillOf(doc, body);
  if (!skill) return [];
  const faults: Fault[] = [];
  const folder = folderOf(doc);
  if (doc.name.includes("/") && skill.header.name !== folder)
    faults.push({ kind: "folder", folder });
  const about = [...skill.header.description].length;
  if (about > ABOUT_MOST) faults.push({ kind: "long", many: about });
  const lines = countLines(skill.body);
  if (lines > BODY_MOST) faults.push({ kind: "body", many: lines });
  if (meter && neverChosen(meter, skill.head)) faults.push({ kind: "never-chosen" });
  return faults;
}
