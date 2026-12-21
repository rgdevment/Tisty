import { readFileSync } from "node:fs";
import { join } from "node:path";

export const RULES = JSON.parse(readFileSync(join(import.meta.dirname, "rules.json"), "utf8"));
