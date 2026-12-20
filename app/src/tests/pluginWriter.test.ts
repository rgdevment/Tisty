import { describe, expect, it } from "vitest";
import type { Earlier } from "../api/documents";
import { writerOf, writerWhy } from "../earlier";
import { byPlugin, clientNamed } from "../who";

const one = (via?: string): Earlier => ({
  print: "p",
  replaced: "r",
  bytes: 1,
  here: false,
  by: "device",
  via,
});

describe("a plugin as a writer", () => {
  it("is told apart by its prefix", () => {
    expect(byPlugin("plugin:charts")).toBe(true);
    expect(byPlugin("claude-code")).toBe(false);
    expect(byPlugin(undefined)).toBe(false);
    expect(byPlugin(null)).toBe(false);
  });

  it("is named by its id without the prefix", () => {
    expect(clientNamed("plugin:charts")).toBe("charts");
    expect(clientNamed(undefined)).toBeUndefined();
    expect(clientNamed("plugin:")).toBe("");
  });

  it("shows in history by its id whatever the signing", () => {
    for (const signing of ["named", "agent", "mark"] as const)
      expect(writerOf(one("plugin:charts"), signing)).toBe("charts");
    expect(writerWhy(one("plugin:charts"), "mark")).toBeUndefined();
    expect(writerWhy(one("plugin:charts"), "named")).toBeUndefined();
  });

  it("an agent client is still hidden where signing hides it", () => {
    expect(writerOf(one("some-agent"), "mark")).toBe("◆");
    expect(writerWhy(one("some-agent"), "mark")).toBeDefined();
  });
});
