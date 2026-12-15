import type { Edit } from "./pageEdits";

const LABEL = /^#{1,6}(?:[ \t]|\r?$)/;

const inLabel = (text: string, one: Edit) => {
  const start = text.lastIndexOf("\n", one.from - 1) + 1;
  const ends = text.indexOf("\n", start);
  const end = ends < 0 ? text.length : ends;
  return one.to <= end && LABEL.test(text.slice(start, end));
};

const inHint = (text: string, one: Edit) => {
  const opens = text.lastIndexOf("<!--", one.from);
  const closes = opens < 0 ? -1 : text.indexOf("-->", opens);
  if (closes < 0 || one.from > closes) return false;
  const ends = text.indexOf("\n", closes);
  return one.to <= (ends < 0 ? text.length : ends + 1);
};

// While a task's sections are edited only a name or its hint changes, so nothing written around them goes.
export const lockedOut = (page: Document, text: string, one: Edit) => {
  const look = page.documentElement.classList;
  if (!look.contains("untitled") || !look.contains("shaping") || one.to <= one.from) return false;
  if (inLabel(text, one) || inHint(text, one)) return false;
  return !(one.to === text.length && !text.slice(one.from).trim());
};
