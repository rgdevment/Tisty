import { ending, SEEABLE } from "./files";

const DRAWN_BY_TISTY = "heic";

export const pictured = (href: string): boolean => {
  const kind = ending(href);
  return SEEABLE.includes(kind) || kind === DRAWN_BY_TISTY;
};
