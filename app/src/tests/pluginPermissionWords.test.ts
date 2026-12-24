import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { adopt, spokenTongues } from "../locales";
import { canOf } from "../plugins/keeping";
import { above } from "./above";

// Tisty's table of permissions, as Rust writes it: every id a manifest may ask for.
const TABLE = readFileSync(above("crates/tisty-plugin/src/permission.rs"), "utf8");
const IDS = [...TABLE.matchAll(/(?:rule|changes_tisty)\("([a-z][a-z._]*)"/g)].map(([, id]) => id);

afterEach(() => adopt("en"));

describe("the words for each permission", () => {
  it("reads the whole table", () => {
    expect(IDS).toContain("tasks.read");
    expect(IDS).toContain("ui.open");
    expect(IDS).toContain("settings.tisty");
  });

  // A permission the person is asked for is said in words, in every language Tisty speaks, never as its id.
  it("has a sentence in every language Tisty speaks", () => {
    for (const tongue of spokenTongues()) {
      adopt(tongue.code);
      const unsaid = IDS.filter((id) => canOf(id) === id);
      expect(unsaid, tongue.code).toEqual([]);
    }
  });
});
