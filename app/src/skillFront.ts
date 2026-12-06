import { skillNameFits } from "./skillMaking";

export interface SkillHeader {
  readonly name: string;
  readonly description: string;
}

export type HeadTrouble = "missing" | "unclosed" | "unread" | "lacks";

export interface SkillSplit {
  readonly head: string;
  readonly body: string;
  readonly header: SkillHeader;
  readonly trouble: HeadTrouble | null;
}

const OPEN = /^\uFEFF?---[ \t]*$/;
const SHUT = /^(---|\.\.\.)[ \t]*$/;
const KEY_LINE = /^([A-Za-z0-9_][\w.-]*|"[^"]*"|'[^']*')[ \t]*:(?:[ \t]+(.*)|)$/;
const INDENTED = /^[ \t]/;
const LISTED = /^-(?:[ \t]|$)/;
const COMMENT = /^#/;
const KEYS = ["name", "description"] as const;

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

const guessed = (inner: readonly string[], key: string): string => {
  const line = inner.find((one) => new RegExp(String.raw`^${key}[ \t]*:`, "i").test(one));
  const said = line?.slice(line.indexOf(":") + 1).trim() ?? "";
  return (quoted(said, "'") ?? quoted(said, '"') ?? said).trim();
};

const NONE: SkillHeader = { name: "", description: "" };

export const skillSplit = (words: string): SkillSplit => {
  const lines = words.split("\n");
  const whole = { head: "", body: words };
  if (!OPEN.test(bare(lines[0] ?? ""))) return { ...whole, header: NONE, trouble: "missing" };
  const shut = lines.findIndex((one, at) => at > 0 && SHUT.test(bare(one)));
  if (shut < 0) return { ...whole, header: NONE, trouble: "unclosed" };
  const inner = lines.slice(1, shut).map(bare);
  const entries = inner.some((one) => one.startsWith("\t")) ? null : entriesOf(inner);
  const keys = entries?.flatMap((one) => (one.key === null ? [] : [one.key.toLowerCase()])) ?? [];
  const twice = keys.some((one, at) => keys.indexOf(one) !== at);
  const said = (key: string) => {
    const entry = entries && entryOf(entries, key);
    return entry ? entryValue(inner, entry) : "";
  };
  const name = said("name");
  const description = said("description");
  if (!entries || twice || name === null || description === null)
    return {
      ...whole,
      header: { name: guessed(inner, "name"), description: guessed(inner, "description") },
      trouble: "unread",
    };
  const header = { name, description };
  if (name.trim() === "" || description.trim() === "")
    return { ...whole, header, trouble: "lacks" };
  const head = lines.slice(0, shut + 1).join("\n") + (shut + 1 < lines.length ? "\n" : "");
  return { head, body: words.slice(head.length), header, trouble: null };
};

const YAML_WORDS = ["y", "n", "yes", "no", "true", "false", "on", "off", "null"];
const QUOTED_FOR = /[:#"'\\[\]{}&*!|>%@`]/;

export const scalar = (said: string): string => {
  const flat = said.split(/\s+/).filter(Boolean).join(" ");
  const fits =
    /^\p{Alphabetic}/u.test(flat) &&
    !YAML_WORDS.includes(flat.toLowerCase()) &&
    !QUOTED_FOR.test(flat);
  return fits ? flat : `'${flat.split("'").join("''")}'`;
};

export const headerFits = (header: SkillHeader): boolean =>
  skillNameFits(header.name) && header.description.trim() !== "";

const fresh = (header: SkillHeader, end: string): string =>
  [
    "---",
    `name: ${scalar(header.name)}`,
    `description: ${scalar(header.description)}`,
    "---",
    "",
  ].join(end);

const looseEntries = (inner: readonly string[]): Entry[] =>
  KEYS.flatMap((key) =>
    inner.flatMap((one, from) => {
      if (!new RegExp(String.raw`^${key}[ \t]*:`, "i").test(one)) return [];
      let to = from + 1;
      while (to < inner.length && (inner[to].trim() === "" || INDENTED.test(inner[to]))) to += 1;
      while (to > from + 1 && inner[to - 1].trim() === "") to -= 1;
      return [{ key, from, to }];
    }),
  );

const inPlace = (words: string, header: SkillHeader): string | null => {
  const lines = words.split("\n");
  const shut = lines.findIndex((one, at) => at > 0 && SHUT.test(bare(one)));
  if (shut < 0) return null;
  const inner = lines.slice(1, shut);
  const entries = entriesOf(inner.map(bare)) ?? looseEntries(inner.map(bare));
  const end = lines[0].endsWith("\r") ? "\r" : "";
  const lineOf = (key: (typeof KEYS)[number], entry?: Entry) => {
    const written = entry ? KEY_LINE.exec(bare(inner[entry.from]))?.[1] : undefined;
    return `${written ?? key}: ${scalar(header[key])}${end}`;
  };
  const found = KEYS.map((key) => ({ key, entry: entryOf(entries, key) }));
  const twice = entries.filter(
    (one) =>
      one.key !== null &&
      KEYS.some((key) => key === one.key?.toLowerCase()) &&
      !found.some((first) => first.entry === one),
  );
  const kept = [...inner];
  for (const { key, entry } of [
    ...found.flatMap((one) => (one.entry ? [{ key: one.key, entry: one.entry }] : [])),
    ...twice.map((entry) => ({ key: null, entry })),
  ].sort((one, two) => two.entry.from - one.entry.from))
    kept.splice(entry.from, entry.to - entry.from, ...(key ? [lineOf(key, entry)] : []));
  const lead = found.filter((one) => !one.entry).map((one) => lineOf(one.key));
  return [lines[0], ...lead, ...kept, ...lines.slice(shut)].join("\n");
};

// A closed block is mended where it stands: one put above it would leave the old one as loose words.
export const withSkillHeader = (words: string, header: SkillHeader): string => {
  const split = skillSplit(words);
  const same = split.header.name === header.name && split.header.description === header.description;
  if (split.trouble === null && same) return words;
  const placed =
    split.trouble === "missing" || split.trouble === "unclosed" ? null : inPlace(words, header);
  return placed ?? fresh(header, words.includes("\r\n") ? "\r\n" : "\n") + words;
};
