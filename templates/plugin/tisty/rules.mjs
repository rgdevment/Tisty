import { readFileSync } from "node:fs";

export const RULES = JSON.parse(readFileSync(new URL("./rules.json", import.meta.url), "utf8"));
