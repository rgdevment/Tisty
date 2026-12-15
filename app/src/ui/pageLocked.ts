import type { Edit } from "./pageEdits";

const LABEL = /^#{1,6}(?:[ \t]|\r?$)/;

const inLabel = (text: string, one: Edit) => {
  const start = text.lastIndexOf("\n", one.from - 1) + 1;
  const ends = text.indexOf("\n", start);
  const end = ends < 0 ? text.length : ends;
  return one.to <= end && LABEL.test(text.slice(start, end));
};

const labelsIn = (text: string, from: number, to: number): [number, number][] => {
  const found: [number, number][] = [];
  for (let start = text.lastIndexOf("\n", from - 1) + 1; start <= to; ) {
    const ends = text.indexOf("\n", start);
    const end = ends < 0 ? text.length : ends;
    if (LABEL.test(text.slice(start, end))) found.push([start, end]);
    if (ends < 0) break;
    start = end + 1;
  }
  return found;
};

const takenWithWords = (text: string, one: Edit) => {
  const named = labelsIn(text, one.from, one.to);
  if (!named.length) return false;
  let rest = "";
  let at = one.from;
  for (const [start, end] of named) {
    rest += text.slice(at, Math.max(at, start));
    at = Math.max(at, end);
  }
  return Boolean((rest + text.slice(at, one.to)).trim());
};

const inHint = (text: string, one: Edit) => {
  const opens = text.lastIndexOf("<!--", one.from);
  const closes = opens < 0 ? -1 : text.indexOf("-->", opens);
  if (closes < 0 || one.from > closes) return false;
  const ends = text.indexOf("\n", closes);
  return one.to <= (ends < 0 ? text.length : ends + 1);
};

// A task's section names never go with the words around them; while they are edited only a name or its hint changes.
export const lockedOut = (page: Document, text: string, one: Edit) => {
  const look = page.documentElement.classList;
  if (!look.contains("untitled") || one.to <= one.from) return false;
  if (!look.contains("shaping")) return takenWithWords(text, one);
  if (inLabel(text, one) || inHint(text, one)) return false;
  return !(one.to === text.length && !text.slice(one.from).trim());
};
