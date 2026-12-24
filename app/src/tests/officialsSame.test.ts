import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";
import type { Official } from "../plugins/went";

// Typed by every id, so one added or renamed on either side does not pass unseen.
const known: Record<Official, true> = {
  agents: true,
  brainsty: true,
  diagrams: true,
  diary: true,
  ideas: true,
};

it("knows the officials by the same ids as Rust, which says which of them went", () => {
  const rust = readFileSync(resolve("../crates/tisty-plugin/src/bundled.rs"), "utf8");
  const listed = /const OFFICIALS: \[&str; \d+\] = \[([^\]]+)\]/.exec(rust)?.[1] ?? "";
  const ids = Array.from(listed.matchAll(/"([^"]+)"/g), (one) => one[1]);
  expect(ids.sort()).toEqual(Object.keys(known).sort());
});
