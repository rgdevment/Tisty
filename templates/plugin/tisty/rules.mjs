import { readFileSync } from "node:fs";

/** What Tisty holds every plugin to, written by Tisty itself: see `rules.json`. */
export const RULES = JSON.parse(readFileSync(new URL("./rules.json", import.meta.url), "utf8"));
