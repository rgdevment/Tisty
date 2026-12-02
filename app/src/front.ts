import { type Design, fields, frontLines, keyed, laidIn, type Paper } from "tisty-editor/read";

export const unfronted = (body: string): string => {
  const held = frontLines(body);
  if (!held) return body;
  return body.replace(/^﻿/, "").split("\n").slice(held.length).join("\n");
};

export const frontTags = (body: string): string[] =>
  fields(body)
    .filter((one) => /^tags?$/i.test(one.key))
    .flatMap((one) => one.values.flatMap((value) => value.split(/[, ]/)))
    .map((word) => word.replace(/^#+/, ""))
    .filter((word) => word !== "");

export const valuesIn = (body: string, key: string): string[] | undefined =>
  keyed(fields(body), key);

export const landscapeIn = (body: string): boolean => laidIn(body).landscape;

export const sheetsIn = (body: string): boolean => laidIn(body).sheets;

export const notedIn = (body: string): boolean =>
  valuesIn(body, "view")?.[0]?.toLowerCase() === "notes";

export const brainstormIn = (body: string): boolean =>
  valuesIn(body, "brainstorm")?.[0]?.toLowerCase() === "on";

// What a page is unless it says otherwise is never written down, so only a change from it is.
const withProperty = (body: string, key: string, value: string | null): string => {
  const line = body.includes("\r\n") ? "\r\n" : "\n";
  const lead = body.startsWith("\uFEFF") ? "\uFEFF" : "";
  const plain = body.slice(lead.length).split(line).join("\n");
  const held = frontLines(plain);
  const added = value === null ? [] : [`${key}: ${value}`];
  let made: string;
  if (!held) {
    made = added.length ? `---\n${added[0]}\n---\n${plain}` : plain;
  } else {
    const named = new RegExp(String.raw`^${key}\s*:`, "i");
    let dropping = false;
    const inside = held.slice(1, -1).filter((one) => {
      // A key's indented lines are its values, so they go with it and no other key's do.
      if (/^[ \t]+\S/.test(one)) return !dropping;
      dropping = named.test(one);
      return !dropping;
    });
    const kept = [...inside, ...added];
    const rest = plain.split("\n").slice(held.length).join("\n");
    made = kept.some((one) => one.trim())
      ? `---\n${kept.join("\n")}\n${held[held.length - 1]}\n${rest}`
      : rest.replace(/^\n/, "");
  }
  return lead + made.split("\n").join(line);
};

/** A front matter line set, or taken out with `null`, leaving every other line as it was written. */
export const withField = (body: string, key: string, value: string | null): string =>
  withProperty(body, key, value);

export const withPaper = (body: string, paper: Paper): string =>
  withProperty(body, "paper", paper === "a4" ? null : paper);

export const withLandscape = (body: string, landscape: boolean): string =>
  withProperty(body, "orientation", landscape ? "landscape" : null);

export const withDesign = (body: string, design: Design): string =>
  design === "tisty" && laidIn(body).design === "tisty"
    ? body
    : withProperty(body, "design", design === "tisty" ? null : design);

export const withSheets = (body: string, on: boolean): string =>
  withProperty(body, "sheets", on ? "on" : null);
