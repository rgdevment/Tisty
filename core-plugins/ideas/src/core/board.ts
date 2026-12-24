import { HUES, hueOf, stampOf } from "./note.ts";

export const IDEA_AT_MOST = 140;

export interface Note {
  readonly heading: string;
  readonly text: string;
}

// Which one it is among those with the same heading and the same words.
export interface Among {
  readonly at: number;
  readonly of: number;
}

const ALONE: Among = { at: 0, of: 1 };

export type Change = (body: string) => string;

interface Cut {
  readonly ending: string;
  readonly head: readonly string[];
  readonly blocks: readonly (readonly string[])[];
}

const OPENER = /^\s*>\s*\[!idea\](.*)$/is;
const FENCE = /^[> \t]*(```|~~~)/;
const QUOTED = /^\s*>/;

function cut(body: string): Cut {
  const head: string[] = [];
  const blocks: string[][] = [];
  let fenced = false;
  let fencedInQuote = false;
  let quoting = false;
  for (const line of body.split(/\r?\n/)) {
    const quoted = QUOTED.test(line);
    // Markdown ends a fence opened inside a quote where the quote ends, closed or not.
    if (fenced && fencedInQuote && !quoted) fenced = false;
    const opens = !fenced && !quoting && OPENER.test(line);
    if (FENCE.test(line)) {
      fencedInQuote = !fenced && quoted;
      fenced = !fenced;
    }
    quoting = quoted;
    if (opens) blocks.push([line]);
    else (blocks.at(-1) ?? head).push(line);
  }
  return { ending: body.includes("\r\n") ? "\r\n" : "\n", head, blocks };
}

const noteOf = (block: readonly string[]): Note => ({
  heading: (OPENER.exec(block[0])?.[1] ?? "").trim(),
  text: block
    .slice(1)
    .map((line) => line.replace(/^\s*> ?/, ""))
    .join("\n")
    .trim(),
});

const blockOf = ({ heading, text }: Note): string[] => [
  `> [!IDEA] ${heading}`,
  ...(text ? text.split("\n").map((line) => (line ? `> ${line}` : ">")) : []),
  "",
];

function sewn({ ending, head, blocks }: Cut): string {
  const spaced = blocks.map((block, at) =>
    at < blocks.length - 1 && block.at(-1) !== "" ? [...block, ""] : block,
  );
  const lines = [...head, ...spaced.flat()];
  while (lines.length && lines.at(-1) === "") lines.pop();
  return `${lines.join(ending)}${ending}`;
}

const same = (one: Note, other: Note): boolean =>
  one.heading === other.heading && one.text === other.text;

export const notesOf = (body: string): Note[] => cut(body).blocks.map(noteOf);

export function amongOf(notes: readonly Note[]): Among[] {
  const said = ({ heading, text }: Note) => `${heading}\n${text}`;
  const many = new Map<string, number>();
  const at = notes.map((note) => {
    const before = many.get(said(note)) ?? 0;
    many.set(said(note), before + 1);
    return before;
  });
  return notes.map((note, i) => ({ at: at[i], of: many.get(said(note)) ?? 1 }));
}

export function introOf(body: string): string {
  const { head } = cut(body);
  const closes =
    head[0]?.trim() === "---"
      ? head.findIndex((line, at) => at > 0 && /^(---|\.\.\.)$/.test(line.trim()))
      : -1;
  const rest = head.slice(closes + 1);
  const title = rest.findIndex((line) => line.startsWith("# "));
  return rest
    .slice(title + 1)
    .join("\n")
    .trim();
}

// Found by what it says and not by its place, so a change still lands where it belongs if the sheet moved meanwhile.
// With one of its equals gone there is no telling which is left, so it counts as gone too.
const placeOf = (notes: readonly Note[], note: Note, { at, of }: Among): number => {
  const equals = notes.flatMap((one, i) => (same(one, note) ? [i] : []));
  return equals.length < of ? -1 : equals[at];
};

const onNote =
  (note: Note, among: Among, put: readonly (readonly string[])[]): Change =>
  (body) => {
    const sheet = cut(body);
    const place = placeOf(sheet.blocks.map(noteOf), note, among);
    if (place < 0) return body;
    return sewn({
      ...sheet,
      blocks: sheet.blocks.flatMap((one, i) => (i === place ? put : [one])),
    });
  };

export const dropped = (note: Note, among = ALONE): Change => onNote(note, among, []);

export const added =
  (note: Note): Change =>
  (body) => {
    const sheet = cut(body);
    return sewn({ ...sheet, blocks: [...sheet.blocks, blockOf(note)] });
  };

// Someone else may have changed or removed the idea meanwhile: what the person wrote is kept beside theirs.
export const rewritten = (note: Note, text: string, among = ALONE): Change => {
  const will = { heading: note.heading, text };
  const inPlace = onNote(note, among, [blockOf(will)]);
  return (body) => {
    const there = notesOf(body);
    const lost = placeOf(there, note, among) < 0 && !there.some((one) => same(one, will));
    return lost && text ? added(will)(body) : inPlace(body);
  };
};

// One that came meanwhile, and so is in no order, goes last: the newest is shown first.
export const ordered =
  (order: readonly Note[]): Change =>
  (body) => {
    const sheet = cut(body);
    const left = [...sheet.blocks];
    const placed = order.flatMap((note) => {
      const at = left.findIndex((block) => same(noteOf(block), note));
      return at < 0 ? [] : left.splice(at, 1);
    });
    return sewn({ ...sheet, blocks: [...placed, ...left] });
  };

export function shifted<T>(all: readonly T[], from: number, to: number): T[] {
  const next = [...all];
  next.splice(to, 0, ...next.splice(from, 1));
  return next;
}

export function bornHeading(body: string, at: Date, roll = Math.random()): string {
  const last = hueOf(notesOf(body).at(-1)?.heading ?? "");
  const many = HUES.length;
  let picked = Math.floor(roll * many) % many;
  if (picked === last) picked = (picked + 1 + (Math.floor(roll * 1000) % (many - 1))) % many;
  return `${stampOf(at)} · ${HUES[picked]}`;
}
