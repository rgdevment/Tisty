import { beforeEach, describe, expect, it } from "vitest";
import {
  asksOf,
  BROUGHT_ELSEWHERE,
  broughtSaid,
  NOT_BROUGHT,
  RECORDS_UNREAD,
} from "../hookBringers";
import { adopt, t } from "../locales";
import { saidPlainly } from "../refusal";

const SAIDS = ["pill", "twice", "ask", "extras", "mendGo", "mendOut"] as const;

const PLUGIN = {
  pill: "hooksPlugged",
  twice: "hooksTwice",
  ask: "hooksAskPlugin",
  extras: "extrasByPlugin",
  mendGo: "mendHooksGo",
  mendOut: "mendHooksOut",
};

const EXTENSION = {
  pill: "hooksPluggedExtension",
  twice: "hooksTwiceExtension",
  ask: "hooksAskExtension",
  extras: "extrasByExtension",
  mendGo: "mendHooksGoExtension",
  mendOut: "mendHooksOutExtension",
};

beforeEach(() => adopt("en"));

describe("the word for who brings an agent's hooks", () => {
  it.each(SAIDS)("picks the plugin's %s word for Claude Code", (said) => {
    expect(broughtSaid("claude-code", said)).toBe(PLUGIN[said]);
  });

  it.each(SAIDS)("picks the extension's %s word for Gemini CLI", (said) => {
    expect(broughtSaid("gemini-cli", said)).toBe(EXTENSION[said]);
  });

  it("reads the agent's id inside a WSL distro too", () => {
    expect(broughtSaid("wsl:Ubuntu:claude-code", "pill")).toBe("hooksPlugged");
    expect(broughtSaid("wsl:Ubuntu:gemini-cli", "pill")).toBe("hooksPluggedExtension");
    expect(broughtSaid("wsl:Debian 12:gemini-cli", "ask")).toBe("hooksAskExtension");
  });

  it("has no word for an agent nothing brings hooks to", () => {
    for (const id of ["cursor", "codex", "copilot", "antigravity", "devin", "", "wsl:Ubuntu:codex"])
      for (const said of SAIDS) expect(broughtSaid(id, said), `${id} ${said}`).toBeUndefined();
  });

  it("does not take an id that only ends or starts like one", () => {
    expect(broughtSaid("my-claude-code", "pill")).toBeUndefined();
    expect(broughtSaid("claude-code-2", "pill")).toBeUndefined();
    expect(broughtSaid("gemini", "pill")).toBeUndefined();
  });

  it.each(["en", "es"] as const)("has every word written in %s", (lang) => {
    adopt(lang);
    for (const words of [PLUGIN, EXTENSION])
      for (const said of SAIDS) {
        const text = t(words[said] as Parameters<typeof t>[0]);
        expect(text.length, words[said]).toBeGreaterThan(3);
        expect(text, words[said]).not.toBe(words[said]);
      }
  });
});

describe("the ask words of a list of agents", () => {
  it("is empty when no agent has one", () => {
    expect(asksOf([])).toEqual([]);
    expect(asksOf([{ id: "cursor" }, { id: "codex" }])).toEqual([]);
  });

  it("gives the plugin's for Claude Code and the extension's for Gemini CLI", () => {
    expect(asksOf([{ id: "claude-code" }])).toEqual(["hooksAskPlugin"]);
    expect(asksOf([{ id: "gemini-cli" }])).toEqual(["hooksAskExtension"]);
  });

  it("gives each once, in the order the agents come", () => {
    expect(asksOf([{ id: "gemini-cli" }, { id: "cursor" }, { id: "claude-code" }])).toEqual([
      "hooksAskExtension",
      "hooksAskPlugin",
    ]);
    expect(
      asksOf([
        { id: "claude-code" },
        { id: "wsl:Ubuntu:claude-code" },
        { id: "gemini-cli" },
        { id: "wsl:Ubuntu:gemini-cli" },
      ]),
    ).toEqual(["hooksAskPlugin", "hooksAskExtension"]);
  });
});

describe("the codes of a refusal that say who brings the hooks", () => {
  it("lists the plugin's and the extension's together", () => {
    expect(BROUGHT_ELSEWHERE).toEqual(["hooksByPlugin", "hooksByExtension"]);
    expect(NOT_BROUGHT).toEqual(["hooksNotByPlugin", "hooksNotByExtension"]);
    expect(RECORDS_UNREAD).toEqual(["hooksRecordUnread", "hooksExtensionUnread"]);
  });

  it.each([...BROUGHT_ELSEWHERE, ...NOT_BROUGHT, ...RECORDS_UNREAD])(
    "has %s known to the refusals, with a sentence of its own",
    (code) => {
      const said = saidPlainly({ code, name: "/s.json" });
      expect(said.length).toBeGreaterThan(10);
      expect(said).not.toContain(code);
    },
  );

  it("names the Tisty extension for the extension's codes and the plugin for the plugin's", () => {
    expect(saidPlainly({ code: "hooksByExtension" })).toContain("extension");
    expect(saidPlainly({ code: "hooksNotByExtension" })).toContain("extension");
    expect(saidPlainly({ code: "hooksExtensionUnread", name: "/s.json" })).toContain("/s.json");
    expect(saidPlainly({ code: "hooksByPlugin" })).toContain("plugin");
  });
});

describe("ids that look like the names every object has", () => {
  it.each(["toString", "constructor", "__proto__", "wsl:Ubuntu:toString", "a:b:constructor"])(
    "gives no word for %s and does not throw",
    (id) => {
      for (const said of SAIDS) expect(broughtSaid(id, said)).toBeUndefined();
      expect(asksOf([{ id }])).toEqual([]);
    },
  );
});
