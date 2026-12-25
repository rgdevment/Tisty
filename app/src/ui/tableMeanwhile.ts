import { bytesAt, charsAt } from "tisty-editor/read";
import { spanAfter } from "./pageClash";
import { applied, changeOf, type Span } from "./pageEdits";
import { wordsAsked } from "./pageLate";
import { fenceAfter, fenceLine } from "./pageLists";

const BYTES = new TextEncoder();

const grownBy = (was: string, now: string) => {
  const moved = changeOf(was, now);
  return BYTES.encode(moved.insert).length - BYTES.encode(was.slice(moved.from, moved.to)).length;
};

// The table's end in the text after its own edit, the only change between the two.
export const endAfter = (was: string, next: string, at: readonly [number, number]) =>
  charsAt(next, at[1] + grownBy(was, next));

/** The fence or the run of lines the words stand in, up to the break that ends it. */
const blockAround = (text: string, { from, to }: Span): Span => {
  let open: ReturnType<typeof fenceAfter> = null;
  let apart = true;
  let start = 0;
  let end = text.length;
  let at = 0;
  for (const line of text.split("\n")) {
    const next = fenceAfter(open, line);
    const inside = open !== null && (next === open || (next === null && fenceLine(line) !== null));
    const words = line.trim() !== "";
    if (!inside && words && (apart || open !== null || next !== null)) {
      if (at <= from) start = at;
      else if (at >= to) {
        end = at;
        break;
      }
    }
    apart = inside ? next === null : !words;
    open = next;
    at += line.length + 1;
  }
  const feed = text.indexOf("\n", start + text.slice(start, end).trimEnd().length);
  return { from: start, to: Math.max(to, feed < 0 ? text.length : feed + 1) };
};

// Whether the place found is in a block that says what another one said, whole or, when more than its own changed, in part.
const inAnother = (was: string, now: string, block: Span, at: Span) => {
  const there = blockAround(now, at);
  const says = now.slice(there.from, there.to);
  const others = [was.slice(0, block.from), was.slice(block.to)];
  if (others.some((one) => `\n${one}`.includes(`\n${says}`))) return true;
  const theirs = changeOf(was, now);
  if (theirs.from >= block.from && theirs.to <= block.to) return false;
  const own = new Set(was.slice(block.from, block.to).split("\n"));
  const rest = new Set(others.join("\n").split("\n"));
  return says.split("\n").some((line) => rest.has(line) && !own.has(line));
};

// The same letters within a longer block are not the block.
const wholeAt = (text: string, piece: string, at: number) => {
  const there = blockAround(text, { from: at, to: at });
  const rest = text.slice(at + piece.length, there.to);
  return text.startsWith(piece, at) && there.from === at && !rest.trim();
};

export const laidOver = (was: string, next: string, now: string): string | null => {
  if (now === was || now === next) return next;
  const ours = changeOf(was, next);
  const block = blockAround(was, ours);
  const stands = spanAfter(was, now, [bytesAt(was, block.from), bytesAt(was, block.to)]);
  const start = stands && charsAt(now, stands[0]);
  if (start !== null && wholeAt(now, was.slice(block.from, block.to), start)) {
    const by = start - block.from;
    return applied(now, { from: ours.from + by, to: ours.to + by, insert: ours.insert });
  }
  const span = wordsAsked(was, ours)(now);
  if (!span || inAnother(was, now, block, span)) return null;
  return applied(now, { ...span, insert: ours.insert });
};

const tablesIn = (text: string) => text.match(/^[ \t>]*\|(?: *:?-+:? *\|)+ *$/gm)?.length ?? 0;

/** Whether the table was moved as it was, past another, so its turn on the page is no longer the same. */
export const movedMeanwhile = (was: string, now: string, at: readonly [number, number]) => {
  const theirs = changeOf(was, now);
  const [from, end] = [charsAt(was, at[0]), charsAt(was, at[1])];
  const across = theirs.from < end && theirs.to > from && (theirs.from < from || theirs.to > end);
  const start = now.indexOf(was.slice(from, end));
  return across && start >= 0 && tablesIn(now.slice(0, start)) !== tablesIn(was.slice(0, from));
};

export const rowAskedAgain = (
  was: string,
  now: string,
  at: readonly [number, number],
): [number, number] | null => {
  if (now === was) return null;
  const theirs = changeOf(was, now);
  const end = charsAt(was, at[1]);
  const inside = charsAt(was, at[0]) <= theirs.from && theirs.from < end && theirs.to <= end;
  const lined = was.slice(theirs.from, theirs.to).includes("\n") || theirs.insert.includes("\n");
  if (!inside || lined) return null;
  return [at[0], at[1] + grownBy(was, now)];
};
