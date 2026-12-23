import { HUES, hueOf, stampOf } from "./note";

export const IDEA_AT_MOST = 140;

export interface Note {
  readonly heading: string;
  readonly text: string;
}

export type Change = (body: string) => string;

interface Cut {
  readonly ending: string;
  readonly head: readonly string[];
  readonly blocks: readonly (readonly string[])[];
}

const OPENER = /^\s*>\s*\[!idea\](.*)$/i;
const FENCE = /^[>\s]*(```|~~~)/;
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
const onNote =
  (note: Note, put: (block: readonly string[]) => readonly (readonly string[])[]): Change =>
  (body) => {
    const sheet = cut(body);
    const at = sheet.blocks.findIndex((block) => same(noteOf(block), note));
    if (at < 0) return body;
    return sewn({
      ...sheet,
      blocks: sheet.blocks.flatMap((one, i) => (i === at ? put(one) : [one])),
    });
  };

export const dropped = (note: Note): Change => onNote(note, () => []);

export const added =
  (note: Note): Change =>
  (body) => {
    const sheet = cut(body);
    return sewn({ ...sheet, blocks: [...sheet.blocks, blockOf(note)] });
  };

// Someone else may have changed or removed the idea meanwhile: what the person wrote is kept beside theirs.
export const rewritten = (note: Note, text: string): Change => {
  const will = { heading: note.heading, text };
  const inPlace = onNote(note, () => [blockOf(will)]);
  return (body) => {
    const there = notesOf(body);
    const lost = !there.some((one) => same(one, note) || same(one, will));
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
