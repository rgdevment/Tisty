import { ending, hosting, kept } from "tisty-editor/read";
import { platform } from "tisty-platform";
import { playedAs, SEEABLE } from "tisty-sheet";
import { DOC, docOf } from "./markdown";

export type Preview =
  | { as: "video"; at: string }
  | { as: "audio"; at: string }
  | { as: "file"; at: string; kind: string }
  | { as: "doc"; id: string }
  | { as: "web"; at: string; host: string };

export { named, SEEABLE } from "tisty-sheet";

// Until Tisty says whether it can draw HEIC, the system's word holds; where it cannot, it stays a file.
let heicDrawn = platform.abilities.heicDrawn;

export const drawsHeic = (yes: boolean): void => {
  heicDrawn = yes;
};

export const heicReadable = (): boolean => heicDrawn;

const outside = (href: string): boolean =>
  /^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith("/") || href.startsWith("\\\\");

/// Only the two schemes a person can be shown safely, and never the machine's own paths: what
/// comes back is a name and a host, never something a card would go and load.
export const previewOf = (href: string): Preview | null => {
  const at = href.trim();
  if (!at) return null;

  const paper = docOf(at);
  if (paper) return { as: "doc", id: paper };

  if (outside(at)) {
    const host = hosting(at);
    return host ? { as: "web", at, host } : null;
  }

  const kind = ending(at);
  const as = playedAs(kind);
  if (as) return { as, at };
  if (!kind && !kept(at)) return null;
  return { as: "file", at, kind };
};

export const pictured = (href: string): boolean => {
  const kind = ending(href);
  return !href.startsWith(DOC) && (SEEABLE.includes(kind) || (kind === "heic" && heicDrawn));
};

export { weighed } from "tisty-editor/read";

export const MANY = 150;

export const crowd = (body: string): number => {
  let count = 0;
  let at = body.indexOf("](");
  while (at >= 0) {
    const end = body.indexOf(")", at + 2);
    if (end < 0) break;
    const href = body
      .slice(at + 2, end)
      .trim()
      .replace(/^<|>$/g, "");
    const seen = previewOf(href);
    if (seen && seen.as !== "web") count += 1;
    at = body.indexOf("](", end + 1);
  }
  return count;
};
