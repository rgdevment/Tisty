import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { AgentDoc, HookOverride, HookTried } from "tisty-api";
import { hookAgentNamed } from "../../src/core/assistants.ts";
import { addressOf, unfronted } from "../../src/core/front.ts";
import { latest } from "../../src/core/latest.ts";
import { faultsOf, skillOf } from "../../src/core/skill-head.ts";
import { meterFor } from "../../src/core/skill-use.ts";
import { formatOf, noteOf, sizeOf, syncsOf } from "../../src/ui/saying/facts.ts";
import { standsSaid, toolsNamed, triedSaid, warningsOf } from "../../src/ui/saying/hooks.ts";
import { usesSaid } from "../../src/ui/saying/skills.ts";
import { stamped } from "../../src/words/format.ts";
import { wordsIn } from "../../src/words/index.ts";
import { weigh } from "../../src/words/weigh.ts";
import { doc, hookLook, place, skillBody, skillDoc, skillMeter } from "../samples.ts";

const words = wordsIn("en");
const headed = (...lines: string[]) =>
  ["---", "agent: a.md", "---", "---", ...lines, "---", "text"].join("\n");

describe("the header of a skill", () => {
  const read = (...lines: string[]) => skillOf(skillDoc(), headed(...lines))?.header;

  it("is read as YAML writes it, plain, quoted or in a block", () => {
    assert.deepEqual(read("name: 'it''s'", 'description: "a \\"b\\""'), {
      name: "it's",
      description: 'a "b"',
    });
    assert.deepEqual(read("name: tidy", "# a note", "", "description: |", "  one", "  two"), {
      name: "tidy",
      description: "one\ntwo",
    });
    assert.deepEqual(read("name: tidy", "description: >-", "  one", "", "  two"), {
      name: "tidy",
      description: "one  two",
    });
    assert.deepEqual(read("name: tidy", "description: one", "  two"), {
      name: "tidy",
      description: "one two",
    });
    assert.equal(read("name: tidy", 'description: "a\\qb"')?.description, "a\\qb");
  });

  it("is not read when YAML would refuse it or take it for something else", () => {
    for (const lines of [
      ["name: tidy"],
      ["name: tidy", "description: a: b"],
      ["name: tidy", "description: a #b"],
      ["name: tidy", "description: [a]"],
      ["name: tidy", "description: 'a"],
      ["name: tidy", 'description: "a'],
      ["name: tidy", "name: other", "description: a"],
      ["name: tidy", "description:", "- a"],
      ["name: tidy", "\tdescription: a"],
      ["not a key"],
    ])
      assert.equal(read(...lines), undefined, lines.join(" / "));
    assert.equal(skillOf(skillDoc(), "no header"), null);
    assert.equal(skillOf(skillDoc(), "---\nname: tidy"), null);
    assert.equal(skillOf(doc(), skillBody()), null);
  });

  it("is faulted only for what keeps the skill from being chosen", () => {
    const chosen = skillMeter({ byAgent: 0, byPerson: 3, unseenIn: [] });
    const kinds = (body: string, over: AgentDoc = skillDoc()) =>
      faultsOf(over, body, chosen).map((one) => one.kind);
    assert.deepEqual(kinds(skillBody()), ["never-chosen"]);
    const forThePerson = skillBody().replace("name:", "disable-model-invocation: true\nname:");
    assert.deepEqual(kinds(forThePerson), []);
    assert.deepEqual(faultsOf(skillDoc(), "no header"), []);
  });
});

describe("the front of a document", () => {
  it("says where it lives, one address or a list, past a byte order mark", () => {
    assert.deepEqual(addressOf("\uFEFF---\nagent: [ 'a.md', \"crlf\" ]\n---\n"), ["a.md", "crlf"]);
    assert.deepEqual(addressOf("---\nagent:\n---\n"), []);
    assert.equal(unfronted("no front"), "no front");
  });
});

describe("what is said of a file", () => {
  it("tells its format with its line ends, mark and missing newline", () => {
    const body = "---\nagent: [a/guard.sh, crlf, bom, open-end]\n---\n";
    assert.equal(
      formatOf(doc({ code: true }), body, words),
      "SH · CRLF · BOM · no newline at the end",
    );
    assert.equal(formatOf(doc({ code: true }), "", words), "Plain text · LF");
    assert.equal(
      formatOf(doc(), "---\nagent: [a.md, as-is]\n---\n", words),
      "Markdown · line endings as written",
    );
  });

  it("warns past what Antigravity reads, and weighs other kinds without warning", () => {
    const heavy = place({ agent: "antigravity", bytes: 25_000 });
    assert.equal(sizeOf(doc(), heavy, words)?.tone, "red");
    assert.deepEqual(sizeOf(doc({ kind: "skill" }), heavy, words), { value: "25.0 kB" });
    assert.equal(sizeOf(doc(), place({ bytes: null }), words), null);
  });

  it("notes how a place takes the rule", () => {
    const note = (over: Parameters<typeof place>[0]) => noteOf(doc(), place(over), words);
    assert.equal(note({ state: { kind: "fronted" } }), "Not for this agent");
    assert.match(note({ agent: "copilot" }) ?? "", /^Copilot CLI reads it/);
    assert.equal(note({ shared: 2 }), "together with one other document");
    assert.equal(note({ shared: 4 }), "together with 3 other documents");
    assert.equal(note({}), null);
  });

  it("says whether it syncs here, and why not", () => {
    const paused = place({ state: { kind: "off" }, name: "Codex" });
    const barred = place({ state: { kind: "no-consent" } });
    const cases: readonly (readonly [Partial<AgentDoc>, string])[] = [
      [{ folderOff: true }, "No, Agents does not sync"],
      [{ here: "declined" }, "No: not on this computer"],
      [{ places: [] }, "No"],
      [{ places: [barred] }, "Not allowed"],
      [{ places: [paused] }, "Paused"],
      [{ places: [place(), paused] }, "Yes, except Codex (paused)"],
      [{ kind: "memory" }, "Tisty only reads it"],
    ];
    for (const [over, said] of cases) assert.equal(syncsOf(doc(over), words), said);
    assert.equal(
      syncsOf(doc({ proposal: {} as AgentDoc["proposal"] }), words),
      "Yes · an agent's change waits for your approval",
    );
  });
});

describe("how a try ended", () => {
  const tried = (over: Partial<HookTried> = {}): HookTried => ({
    answer: "done",
    code: 1,
    error: null,
    timedOut: false,
    tookMs: 1,
    needs: null,
    ...over,
  });

  it("says what the exit code does at each moment", () => {
    const said = (event: Parameters<typeof triedSaid>[1], over?: Partial<HookTried>) =>
      triedSaid(tried(over), event, undefined, words);
    assert.equal(said("before-tool"), "It ended with 1: it lets the call through");
    assert.equal(said("stop"), "It ended with 1: the turn ends");
    assert.equal(said("stop", { code: 2 }), "It ended with 2: it hands the turn back once");
    assert.equal(said("after-tool", { code: null }), "It ended with ?: it lets the call through");
    assert.equal(said("stop", { timedOut: true }), "It ran out of time: it lets the call through");
    assert.match(said("stop", { needs: "py" }), /^Nothing on this computer runs a \.py script/);
  });

  it("names a family of tools, or leaves it as it came", () => {
    assert.equal(toolsNamed("write", words), "Writing files");
    assert.equal(toolsNamed("web", words), "web");
    assert.equal(toolsNamed(undefined, words), "");
    assert.equal(hookAgentNamed("other"), "other");
  });
});

describe("figures and refusals in words", () => {
  it("says how a skill was used, by whom", () => {
    assert.equal(usesSaid(skillMeter({ uses: 0 }), words), "Not used in 30 days");
    const by = (over: Parameters<typeof skillMeter>[0]) =>
      usesSaid(skillMeter({ lastAt: null, ...over }), words);
    assert.equal(by({ byPerson: 0 }), "3 times in 30 days · all chosen by the agent");
    assert.equal(by({ byAgent: 0 }), "3 times in 30 days · typed by you");
    assert.equal(by({ byAgent: 0, byPerson: 0 }), "3 times in 30 days");
  });

  it("finds the figures of a skill by its folder, however it was typed", () => {
    assert.equal(meterFor([skillMeter({ name: "/Tidy!" })], "tidy")?.uses, 3);
    assert.equal(meterFor([skillMeter()], "!"), undefined);
  });

  it("weighs bytes in the unit that reads best", () => {
    assert.equal(weigh(Number.NaN), "—");
    assert.equal(weigh(999_999), "1.0 MB");
    assert.equal(weigh(12), "12 B");
  });

  it("stamps today by the hour and another day with its date", () => {
    const now = new Date("2026-06-10T12:00:00Z");
    assert.doesNotMatch(stamped(words, "2026-06-10T09:00:00Z", now), /Jun/);
    assert.match(stamped(words, "2026-06-01T12:00:00Z", now), /Jun 1/);
  });

  it("asks as often as told and hears only the last answer, or its failure", async () => {
    const heard: unknown[] = [];
    const ask = latest(
      async (fails: boolean) => {
        if (fails) throw "no";
        return "yes";
      },
      (value) => heard.push(value),
      (why) => heard.push(why),
    );
    await Promise.all([ask(true), ask(false)]);
    await ask(true);
    assert.deepEqual(heard, ["yes", "no"]);
  });
});

describe("a hook Tisty leaves out so as not to override the person's", () => {
  const stands = (wouldOverride: HookOverride) => {
    const [seat] = hookLook().places;
    assert.ok(seat);
    return standsSaid({ ...seat, state: "would-override", wouldOverride }, words);
  };

  for (const [why, event, said] of [
    [
      "settings",
      "PreToolUse",
      "Your ~/.factory/settings.json has hooks of your own at PreToolUse, which Tisty's would override, so move them to ~/.factory/hooks.json or make them again with /hooks in Droid, and try again.",
    ],
    [
      "legacy",
      null,
      "Droid reads your hooks from the old ~/.factory/hooks/hooks.json, which Tisty's would override, so move that file to ~/.factory/hooks.json and try again.",
    ],
    [
      "emptied",
      "Stop",
      "Your ~/.factory/hooks.json leaves Stop as an empty list, so take that list out and try again.",
    ],
  ] as const)
    it(`says what would be overridden and how to mend it: ${why}`, () => {
      assert.equal(stands({ why, event }), said);
    });
});

describe("a hook while the agents' door is closed", () => {
  const SHUT = "The agents' door is closed, so the hook lets everything through without running";

  it("is said before any other warning, and not with the door open", () => {
    const over = { state: "registered" as const, kept: false, needs: "py" };
    const open = warningsOf(hookLook(over), words);
    assert.ok(open.length > 0 && !open.includes(SHUT));
    assert.deepEqual(warningsOf(hookLook({ ...over, doorOpen: false }), words), [SHUT, ...open]);
  });
});
