import { describe, expect, it } from "vitest";
import {
  blanksFrom,
  breaksFrom,
  feedsFrom,
  oneFeedLeft,
  oneFeedOf,
  runFrom,
  unbroken,
  wordRunFrom,
} from "../ui/tails";

const PIECES = ["\r", "\n", " ", "a", "&nbsp;"];
const grown = (size: number): string[] =>
  size === 0 ? [""] : grown(size - 1).flatMap((head) => PIECES.map((piece) => head + piece));
const SAMPLES = [
  "",
  "abc",
  "\n",
  "\r",
  "\r\n",
  "\n\n\n",
  "\r\n\r\n\r\n",
  "a\r\n\n\r\n",
  "a\r\r\n",
  "a\r",
  "\ra",
  "a\rb\n\n",
  "a b  ",
  "  a",
  "a \t\n",
  "one two",
  "x\n\n&nbsp;",
  "x\n\n&nbsp;\n\n&nbsp;",
  "x\r\n\r\n&nbsp;\n\n&nbsp;  \n",
  "x\n\n&nbsp;\n&nbsp;",
  "x\n\n&nbsp",
  "x\n&nbsp;",
  "\n\n&nbsp;",
  "&nbsp;",
  "x\n\n&nbsp;x",
  "x\n\r\n&nbsp;",
  "x\r\r\n&nbsp;",
];

const slow = (text: string, work: (text: string) => unknown) => {
  const started = performance.now();
  work(text);
  return performance.now() - started;
};

const agrees = (text: string) => {
  expect(text.slice(runFrom(text, "\n"))).toBe(/\n+$/.exec(text)?.[0] ?? "");
  expect(text.slice(runFrom(text, "\r\n"))).toBe(/[\r\n]+$/.exec(text)?.[0] ?? "");
  expect(breaksFrom(text)).toBe(text.length - (/[\r\n]+$/.exec(text)?.[0] ?? "").length);
  expect(unbroken(text)).toBe(text.replace(/[\r\n]+$/, ""));
  expect(text.slice(feedsFrom(text))).toBe(/(\r?\n)+$/.exec(text)?.[0] ?? "");
  expect(text.slice(wordRunFrom(text))).toBe(/\S*\s*$/.exec(text)?.[0] ?? "");
  expect(oneFeedLeft(text)).toBe(text.replace(/(\r?\n)(?:\r?\n)+$/, "$1"));
  expect(oneFeedOf(text)).toBe(text.replace(/(?:\r?\n)+$/, "\n"));
  expect(blanksFrom(text)).toBe(/(?:\r?\n\r?\n&nbsp;)+\s*$/.exec(text)?.index ?? null);
};

describe("the walks from the end of a text give what the regexes they replaced gave", () => {
  it.each(SAMPLES)("on %j", agrees);

  it("on every mix of up to five pieces", () => {
    for (const text of grown(5)) agrees(text);
  });

  it("reads the usual cases by hand", () => {
    expect(unbroken("a\r\n\n")).toBe("a");
    expect(unbroken("a\rb")).toBe("a\rb");
    expect(feedsFrom("a\r\n\r\n")).toBe(1);
    expect(feedsFrom("a\r\r\n")).toBe(2);
    expect(wordRunFrom("one two  ")).toBe(4);
    expect(oneFeedLeft("a\r\n\r\n\r\n")).toBe("a\r\n");
    expect(oneFeedOf("a\r\n\r\n")).toBe("a\n");
    expect(blanksFrom("x\n\n&nbsp;\n\n&nbsp;  ")).toBe(1);
    expect(blanksFrom("x\n\n&nbsp")).toBeNull();
  });
});

describe("the walks from the end of a text stay fast on a long run", () => {
  const LIMIT = 200;
  const long = `${"\n".repeat(100_000)}x`;
  const crlf = `${"\r\n".repeat(50_000)}x`;
  const spaced = `${" ".repeat(100_000)}x`;
  const blank = `${"\n\n&nbsp;".repeat(12_500)}x`;
  const blankSpaced = `x${"\n\n&nbsp;".repeat(12_500)}${" ".repeat(100_000)}x`;

  it.each([
    ["runFrom", (text: string) => runFrom(text, "\r\n"), [long, crlf]],
    ["breaksFrom", breaksFrom, [long, crlf]],
    ["unbroken", unbroken, [long, crlf]],
    ["feedsFrom", feedsFrom, [long, crlf]],
    ["wordRunFrom", wordRunFrom, [spaced, long]],
    ["oneFeedLeft", oneFeedLeft, [long, crlf]],
    ["oneFeedOf", oneFeedOf, [long, crlf]],
    ["blanksFrom", blanksFrom, [blank, blankSpaced, spaced]],
  ] as const)("%s", (_name, work, inputs) => {
    for (const text of inputs) expect(slow(text, work)).toBeLessThan(LIMIT);
  });
});
