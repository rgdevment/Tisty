import { act } from "react";
import type { AgentDoc, HookLook, AgentLine as Line } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { doc, hookLook, look, meter, place, skillMeter } from "./made";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  hear: vi.fn(),
  call: vi.fn(),
  callForYes: vi.fn(),
}));
vi.mock("../src/bridge", () => ({
  ...bridge,
  Refused: class Refused extends Error {
    readonly said: string | null;
    readonly cause: string | null;
    constructor(code: string, said: string | null = null, cause: string | null = null) {
      super(code);
      this.said = said;
      this.cause = cause;
    }
  },
}));
vi.mock("../src/tree", () => ({ showTree: vi.fn(async () => {}) }));

import { Refused } from "../src/bridge";
import { start } from "../src/card";
import es from "../src/words/es.json";

type Args = Record<string, unknown>;

let shown: AgentDoc | null;
let body: string;
let lines: Line[];
let uncompared: Error | null;
let ended: object;
let hooked: HookLook;
let meters: { hooks: object[]; skills: object[]; countsSkills: boolean };
let calls: { method: string; args: Args }[];
let asked: { method: string; args: Args }[];
let answer: "done" | "declined";
let refusal: Error | null;
let getting: (() => Promise<AgentDoc | null>) | null;
let into: HTMLElement;
let tall: number;
let resized: () => void;
let more: boolean;

const ALL_GRANTED = [
  "agents.write",
  "agents.hooks",
  "agents.resolve",
  "ui.copy",
  "agents.read",
  "docs.read",
];

const rest = (ms = 0) => act(() => vi.advanceTimersByTimeAsync(ms));
const sent = (method: string) =>
  calls.filter((one) => one.method === method).map((one) => one.args);
const heard = (method: string) =>
  bridge.hear.mock.calls.find(([one]) => one === method)?.[1] as (said: unknown) => unknown;
const text = () => document.body.textContent ?? "";
const buttons = (name: string, within: ParentNode = document.body) =>
  [...within.querySelectorAll("button")].filter(
    (one) => one.getAttribute("aria-label") === name || one.textContent?.trim() === name,
  );
const button = (name: string) => buttons(name)[0] as HTMLButtonElement;
const press = async (name: string | HTMLElement) => {
  const one = typeof name === "string" ? button(name) : name;
  expect(one, String(name)).toBeDefined();
  await act(async () => one.click());
  await rest();
};
const pressEscape = async () => {
  await act(async () => {
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true }));
  });
  await rest();
};
const fact = (label: string) =>
  [...document.querySelectorAll("dt")].find((one) => one.textContent === label)?.nextElementSibling
    ?.textContent;
const radio = (label: string) =>
  [...document.querySelectorAll("label")]
    .find((one) => one.textContent?.startsWith(label))
    ?.querySelector("input") as HTMLInputElement;

const started = async (
  over: { locked?: boolean; rowsAbove?: boolean; permissions?: string[]; language?: string } = {},
) => {
  bridge.hello.mockResolvedValue({
    look: look({ language: over.language ?? "en" }),
    card: {
      doc: "d1",
      locked: over.locked ?? false,
      editing: false,
      rowsAbove: over.rowsAbove ?? false,
    },
    permissions: over.permissions ?? ALL_GRANTED,
  });
  into = document.createElement("div");
  into.getBoundingClientRect = () => ({ height: tall }) as DOMRect;
  document.body.append(into);
  await act(async () => start(into));
  await rest();
};

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(run: () => void) {
        resized = run;
      }
      observe() {}
      disconnect() {}
    },
  );
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-06-10T09:00:00Z"));
  shown = doc();
  body = "---\nagent: global/rule/style.md\n---\nUse tabs\n";
  lines = [];
  more = false;
  uncompared = null;
  ended = {};
  hooked = hookLook();
  meters = { hooks: [], skills: [], countsSkills: true };
  calls = [];
  asked = [];
  answer = "done";
  refusal = null;
  getting = null;
  tall = 120.4;
  for (const one of Object.values(bridge)) one.mockReset();
  bridge.call.mockImplementation(async (method: string, args: Args) => {
    calls.push({ method, args });
    if (method === "agents.get") return getting ? getting() : shown;
    if (method === "docs.get") return { body: { text: body }, next: null };
    if (method === "agents.getMeters") return meters;
    if (method === "agents.getHook") return hooked;
    if (method === "agents.getDiff") {
      if (uncompared) throw uncompared;
      return { items: lines, more };
    }
    if (method === "agents.getCopy") return { body: { text: "the whole file" } };
    if (method === "agents.planSkill")
      return {
        items: [{ folder: `{home}/${args.to}`, readers: ["Claude Code"], change: "add" }],
        next: null,
      };
    return null;
  });
  bridge.callForYes.mockImplementation((method: string, args: Args) => {
    calls.push({ method, args });
    asked.push({ method, args });
    return refusal ? Promise.reject(refusal) : Promise.resolve({ answer, id: "x", ...ended });
  });
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
  document.body.className = "";
});

const skillDoc = (over: Partial<AgentDoc> = {}) =>
  doc({
    kind: "skill",
    name: "tidy/SKILL.md",
    here: "away",
    places: [
      place({ path: "{home}/.claude/skills/tidy/SKILL.md", folder: "{home}/.claude/skills" }),
      place({
        agent: "codex",
        name: "Codex",
        path: "{home}/.agents/skills/tidy/SKILL.md",
        folder: "{home}/.agents/skills",
        state: { kind: "pending" },
        readers: ["Codex", "Gemini"],
      }),
    ],
    ...over,
  });
const skillBody = (name = "tidy", about = "Tidies up", many = 3) =>
  `---\nagent: global/skill/tidy/SKILL.md\n---\n---\nname: ${name}\ndescription: ${about}\n---\n${"a line\n".repeat(many)}`;
const hookDoc = (over: Partial<AgentDoc> = {}) =>
  doc({ kind: "hook", name: "guard", here: "hook-waiting", places: [], ...over });
const outside = (over: Parameters<typeof place>[0] = {}) =>
  place({ state: { kind: "outside", mine: true, gone: false }, ...over });
const changed: Line[] = [
  { side: "same", text: "one" },
  { side: "tisty", text: "two" },
  { side: "file", text: "three" },
];

describe("a rule", () => {
  it("says who reads it, its path, size, copies and format", async () => {
    shown = doc({
      places: [
        place({
          readers: ["Claude Code", "Codex"],
          copies: [
            { copy: 1, bytes: 1, pinned: false },
            { copy: 2, bytes: 1, pinned: false },
          ],
        }),
      ],
    });
    await started();
    expect(fact("Read by")).toBe("Claude Code, Codex");
    expect(fact("Written to")).toContain("~/.claude/CLAUDE.md");
    expect(fact("Size")).toBe("1.5 kB");
    expect(fact("File copies")).toBe("2 on this computer · See");
    expect(fact("Format")).toBe("Markdown · LF");
    await press("Copy the path");
    expect(sent("card.copyPath")).toEqual([
      { kind: "agent-place", path: "{home}/.claude/CLAUDE.md" },
    ]);
    expect(sent("ui.copy")).toEqual([]);
  });

  it.each([
    [29 * 1024, "29.7 kB · close to the 32 KiB Codex reads", "text-hue-amber"],
    [40_000, "40.0 kB · past the 32 KiB Codex reads: it leaves the rest unread", "text-hue-red"],
  ])("warns that Codex reads so much of %i bytes", async (bytes, said, tone) => {
    shown = doc({ places: [place({ agent: "codex", name: "Codex", bytes })] });
    await started();
    expect(fact("Size")).toBe(said);
    expect(document.querySelector(`dd .${tone}`)?.textContent).toBe(said);
  });

  it("is copied into another assistant's rule", async () => {
    shown = doc({ copyTo: ["codex"] });
    await started();
    await press("Copy to Codex's rule");
    expect(asked).toEqual([{ method: "agents.copyRule", args: { id: "d1", to: "codex" } }]);
    expect(text()).toContain("Added to Codex's rule, as an edit of yours.");
  });
});

describe("a skill", () => {
  it("shows each folder with its state, and its use and cost", async () => {
    shown = skillDoc();
    body = skillBody();
    meters.skills = [skillMeter()];
    await started();
    const folders = [...document.querySelectorAll("code[title$='SKILL.md']")].map(
      (one) => one.closest("div")?.textContent,
    );
    expect(folders).toHaveLength(2);
    expect(folders[0]).toContain("~/.claude/skillsIn sync");
    expect(folders[0]).toContain("Claude Code1.5 kB · None yet");
    expect(folders[1]).toContain("~/.agents/skillsAbout to be written");
    expect(folders[1]).toContain("CodexGeminiOne copy they read together · 1.5 kB");
    expect(fact("Use")).toBe("3 times in 30 days · last yesterday · the agent chose 2, you 1");
    expect(fact("In context")).toBe("about 120 tokens always · about 900 more when used");
  });

  it("checks its name, its description, its body and that it was never chosen", async () => {
    shown = skillDoc();
    body = skillBody("other", "d".repeat(1025), 501);
    meters.skills = [skillMeter({ byAgent: 0, byPerson: 3 })];
    await started();
    expect(text()).toContain(
      "Your agents find this skill by its folder, tidy: keep the same name.",
    );
    expect(text()).toContain("Its description is 1,025 characters long; the limit is 1,024.");
    expect(text()).toContain("Its body is 501 lines long");
    expect(text()).toContain("The agent has never chosen it by itself");
  });

  it("shows no use when skills are not counted", async () => {
    shown = skillDoc();
    body = skillBody();
    meters = { hooks: [], skills: [skillMeter({ byAgent: 0 })], countsSkills: false };
    await started();
    expect(fact("For whom")).toContain("All your agents");
    expect(fact("Use")).toBeUndefined();
    expect(fact("In context")).toBeUndefined();
    expect(text()).not.toContain("never chosen");
  });

  it("is taken out of this computer where it applies", async () => {
    shown = skillDoc({ here: "applied" });
    await started();
    await press("Take it out of this computer");
    expect(asked).toEqual([{ method: "agents.setHere", args: { id: "d1", here: false } }]);
  });

  it("changes whom it is for, showing what would be written for each choice", async () => {
    shown = skillDoc();
    await started();
    await press("Change");
    expect(button("Save").disabled).toBe(true);
    await press(radio("Only the shared folder"));
    await press(radio("Only Claude Code"));
    expect(sent("agents.planSkill")).toEqual([
      { name: "tidy", from: "global", to: "global" },
      { name: "tidy", from: "global", to: "shared" },
      { name: "tidy", from: "global", to: "claude" },
    ]);
    expect(text()).toContain("~/claude");
    expect(button("Save").disabled).toBe(false);

    answer = "declined";
    await press("Save");
    expect(asked).toEqual([{ method: "agents.moveSkill", args: { id: "d1", to: "claude" } }]);
    expect(button("Save")).toBeDefined();

    answer = "done";
    await press("Save");
    expect(button("Save")).toBeUndefined();
  });

  it("offers one not for everyone to give it to all, with «all» already chosen", async () => {
    shown = skillDoc({ level: "shared" });
    await started();
    await press("Give it to all");
    expect(radio("All your agents").checked).toBe(true);
    expect(sent("agents.planSkill")).toEqual([{ name: "tidy", from: "shared", to: "global" }]);
    expect(button("Give it to all")).toBeUndefined();
    await press("Save");
    expect(asked).toEqual([{ method: "agents.moveSkill", args: { id: "d1", to: "global" } }]);
  });

  it("has no such link when it is already for everyone", async () => {
    shown = skillDoc();
    await started();
    expect(button("Change")).toBeDefined();
    expect(button("Give it to all")).toBeUndefined();
  });
});

describe("a file changed outside Tisty", () => {
  beforeEach(() => {
    shown = doc({ places: [outside()] });
    lines = changed;
  });

  it("says how many lines differ, compares them and shows the whole file", async () => {
    await started();
    expect(sent("agents.getDiff")).toEqual([{ id: "d1", path: "{home}/.claude/CLAUDE.md" }]);
    expect(text()).toContain("Lines that differ: 2");
    expect(text()).toContain("~/.claude/CLAUDE.md no longer says what this document says.");
    expect(document.querySelector("pre")).toBeNull();
    await press("See the file");
    expect(document.querySelector("pre")?.textContent).toContain("+ three");
    await press("The whole file");
    expect(sent("agents.getCopy")).toEqual([{ id: "d1", path: "{home}/.claude/CLAUDE.md" }]);
    expect(document.querySelector("pre")?.textContent).toBe("the whole file");
  });

  it.each([
    ["Bring the change in", "file"],
    ["Overwrite with Tisty", "tisty"],
  ])("keeps a side with «%s»", async (name, side) => {
    await started();
    await press(name);
    expect(asked).toEqual([
      { method: "agents.keep", args: { id: "d1", path: "{home}/.claude/CLAUDE.md", keep: side } },
    ]);
  });

  it("keeps the file's version of one changed on both sides only when it holds one document", async () => {
    shown = doc({ places: [outside({ state: { kind: "both" } })] });
    await started();
    await press("Keep the file's version");
    expect(asked[0].args).toMatchObject({ keep: "file" });
  });

  it.each([
    ["goes to every assistant", { level: "global", places: [outside()] }],
    [
      "is written in two places",
      { level: "claude", places: [outside(), place({ path: "{home}/b.md" })] },
    ],
  ])("does not bring in a long file when its document %s", async (_, over) => {
    more = true;
    shown = doc(over);
    await started();
    expect(text()).toContain("too long to show every line");
    expect(text()).toContain("Lines that differ: 2");
    expect(button("Bring the change in")).toBeUndefined();
    expect(button("Overwrite with Tisty")).toBeDefined();
  });

  it("brings in a long file when its document is written in one place only", async () => {
    more = true;
    shown = doc({ level: "claude", places: [outside()] });
    await started();
    expect(text()).toContain("Only the first 2,000 lines are compared.");
    expect(text()).not.toContain("too long to show every line");
    await press("Bring the change in");
    expect(asked[0]).toMatchObject({ method: "agents.keep", args: { keep: "file" } });
  });

  it("says only that the comparison is cut where nothing could be brought in", async () => {
    more = true;
    shown = doc({ places: [outside({ state: { kind: "both" }, shared: 2 })] });
    await started();
    expect(text()).toContain("Only the first 2,000 lines are compared.");
    expect(text()).not.toContain("too long to show every line");
  });

  it("offers no «keep the file» when the file holds more than one document", async () => {
    shown = doc({ places: [outside({ state: { kind: "both" }, shared: 2 })] });
    await started();
    expect(button("Overwrite with Tisty")).toBeDefined();
    expect(button("Keep the file's version")).toBeUndefined();
  });
});

describe("what Tisty draws itself", () => {
  const rival = { title: "Other", of: { kind: "everyone" as const } };

  it.each([
    ["waits here", { here: "waiting" as const }],
    ["has rivals", { here: "contested" as const, rivals: [rival] }],
    ["was declined", { here: "declined" as const }],
  ])("is not drawn by the card on a rule that %s", async (_, over) => {
    shown = doc({ ...over, places: [] });
    await started();
    expect(document.querySelector("[role=status]")).toBeNull();
    for (const name of ["Apply here", "Not on this computer", "Use «Style» from this computer"])
      expect(button(name)).toBeUndefined();
    expect(text()).not.toMatch(/Apply it to the agents|You chose not to apply|rules here/);
  });

  it("says nothing of memory, nowhere, the folder off, a locked act or a rule's name", async () => {
    shown = doc({ kind: "memory", name: "Bad Name.md", folderOff: true, places: [] });
    await started();
    const memory = text();
    document.body.replaceChildren();
    shown = doc({ name: "Bad Name.md", places: [outside()] });
    await started({ locked: true });
    for (const said of [memory, text()])
      expect(said).not.toMatch(
        /agent writes this file itself|rules for this agent go|No agent on this computer reads|does not sync with your agents|locked or archived|lowercase letters/,
      );
  });

  it("has no row for the header of a skill", async () => {
    shown = skillDoc();
    body = skillBody();
    await started();
    expect(fact("Header")).toBeUndefined();
  });
});

describe("a line a rule is read through", () => {
  it("is put back", async () => {
    shown = doc({ places: [place({ state: { kind: "unled" }, name: "Gemini" })] });
    await started();
    await press("Put the line back");
    expect(asked).toEqual([{ method: "agents.addLead", args: {} }]);
  });
});

describe("the kept copies of a file", () => {
  const copies = [
    { copy: 1, bytes: 10, pinned: true },
    { copy: 2, bytes: 20, pinned: false },
    { copy: 3, bytes: 30, pinned: false },
  ];
  const items = () => [...document.querySelectorAll("li")].map((one) => one.textContent);
  const inRow = (at: number, name: string) => buttons(name, document.querySelectorAll("li")[at])[0];

  beforeEach(() => {
    shown = doc({ places: [place({ copies })] });
  });

  it("are listed newest first and the original last, once asked for", async () => {
    await started();
    expect(items()).toEqual([]);
    await press("See");
    expect(items()).toEqual([
      "copy #3 · 30 BSeePut back in the file",
      "copy #2 · 20 BSeePut back in the file",
      "the original, before Tisty · 10 B · never expiresSeePut back in the file",
    ]);
  });

  it("reads one and puts it back over the file", async () => {
    await started();
    await press("See");
    await press(inRow(1, "See"));
    expect(sent("agents.getCopy")).toEqual([
      { id: "d1", path: "{home}/.claude/CLAUDE.md", copy: 2 },
    ]);
    expect(document.querySelector("li pre")?.textContent).toBe("the whole file");
    await press(inRow(1, "See"));
    expect(document.querySelector("li pre")).toBeNull();
    await press(inRow(2, "Put back in the file"));
    expect(asked).toEqual([
      {
        method: "agents.keep",
        args: { id: "d1", path: "{home}/.claude/CLAUDE.md", keep: "copy", copy: 1 },
      },
    ]);
  });

  it("are also seen from the folder of a skill", async () => {
    shown = skillDoc({ places: [place({ copies, folder: "{home}/.claude/skills" })] });
    await started();
    await press("See");
    expect(items()).toHaveLength(3);
  });

  it.each([
    ["a memory", { kind: "memory" as const }, {}],
    ["a locked document", {}, { locked: true }],
  ])("are read and never put back on %s", async (_, over, how) => {
    shown = doc({ ...over, places: [place({ copies })] });
    await started(how);
    await press("See");
    expect(items()).toHaveLength(3);
    expect(button("Put back in the file")).toBeUndefined();
  });

  it("are not offered without the permission to read them", async () => {
    await started({ permissions: ["agents.write", "ui.copy"] });
    expect(fact("File copies")).toContain("3 on this computer");
    expect(button("See")).toBeUndefined();
    expect(button("Put back in the file")).toBeUndefined();
  });

  it("fold with Escape, and the focus goes back to «See»", async () => {
    await started();
    await press("See");
    await pressEscape();
    expect(items()).toEqual([]);
    expect(document.activeElement).toBe(button("See"));
  });
});

describe("a hook", () => {
  beforeEach(() => {
    shown = hookDoc();
  });

  it("leaves when it runs to Tisty, and registers it", async () => {
    await started();
    expect(fact("Runs")).toBeUndefined();
    await press("Register");
    expect(asked).toEqual([{ method: "agents.setHook", args: { id: "d1", on: true } }]);
    expect(button("Take it out of the agents")).toBeUndefined();
  });

  it("takes out a registered one", async () => {
    hooked = hookLook({ state: "registered" });
    await started();
    await press("Take it out of the agents");
    expect(asked).toEqual([{ method: "agents.setHook", args: { id: "d1", on: false } }]);
  });

  it("registers and takes out in a distro", async () => {
    hooked = hookLook({
      state: "registered",
      distros: [
        { id: "{u}", name: "Ubuntu", state: "registered", kept: true },
        { id: "{d}", name: "Debian", state: "waiting", kept: true },
      ],
    });
    await started();
    await press(buttons("Take it out of the agents")[1]);
    await press("Register");
    expect(asked.map((one) => one.args)).toEqual([
      { id: "d1", on: false, distro: "{u}" },
      { id: "d1", on: true, distro: "{d}" },
    ]);
  });

  it("verifies here and in a distro, and says when nothing can run it", async () => {
    hooked = hookLook({
      needs: "py",
      distros: [{ id: "{u}", name: "Ubuntu", state: "waiting", kept: true }],
    });
    await started();
    expect(text()).not.toContain("Tisty finds nothing here");
    await press("Verify");
    expect(text()).toContain("Tisty finds nothing here to run a .py script.");
    expect(text()).toContain("Claude Code · Registered, runs this Tisty");
    await press(buttons("Verify")[1]);
    expect(sent("agents.getHook")).toContainEqual({ id: "d1", distro: "{u}" });
  });

  it("names the command Tisty looked for when an assistant is not here", async () => {
    const [seat] = hookLook().places;
    hooked = hookLook({
      places: [
        { ...seat, state: "not-installed", sought: "claude" },
        { ...seat, agent: "cursor", name: "Cursor", state: "not-installed" },
      ],
    });
    await started();
    await press("Verify");
    expect(text()).toContain(
      "Claude Code · Not found here: Tisty looks for its claude command on the PATH",
    );
    expect(text()).toContain("Cursor · Not installed here");
  });

  it("shows its score and opens the details", async () => {
    hooked = hookLook({ state: "registered" });
    meters.hooks = [meter()];
    await started();
    expect(text()).toContain("4 of 5");
    expect(text()).not.toContain("Reliability");
    await press("Details");
    expect(text()).toContain("Reliability");
    expect(text()).toContain("Every call was checked.");
    await press("Hide details");
    expect(text()).not.toContain("Reliability");
  });

  it.each([
    ["gemini-cli", "Gemini CLI"],
    ["copilot@work", "GitHub Copilot CLI · copilot@work"],
  ])("names %s in its score as %s", async (name, said) => {
    hooked = hookLook({ state: "registered" });
    const { score } = meter();
    const part = { kind: "fits", grade: 2, why: "unasked", name, advice: null } as const;
    meters.hooks = [meter({ score: { ...score, parts: [part] } })];
    await started();
    await press("Details");
    expect(text()).toContain(`${said} calls it without your yes.`);
  });
});

describe("what writes", () => {
  const WRITERS = [
    "Bring the change in",
    "Overwrite with Tisty",
    "Put the line back",
    "Copy to Codex's rule",
    "Change",
    "Give it to all",
    "Take it out of this computer",
    "Register",
    "Take it out of the agents",
  ];
  const offered = () => WRITERS.filter((name) => button(name));
  const rule = () =>
    doc({
      copyTo: ["codex"],
      places: [outside(), place({ path: "{home}/.gemini/GEMINI.md", state: { kind: "unled" } })],
    });

  it.each([
    ["locked", { locked: true }],
    ["without the permissions", { permissions: ["ui.copy", "agents.resolve"] }],
  ])("is hidden on a rule %s", async (_, over) => {
    shown = rule();
    lines = changed;
    await started({
      ...over,
      permissions: over && "locked" in over ? ALL_GRANTED : ["ui.copy"],
    });
    expect(offered()).toEqual([]);
    expect(button("Copy the path")).toBeDefined();
  });

  it("is all there on a rule that may be written", async () => {
    shown = rule();
    await started();
    expect(offered()).toEqual(WRITERS.slice(0, 4));
  });

  it.each([
    ["locked", { locked: true }],
    ["without the permissions", { permissions: ["ui.copy"] }],
  ])("is hidden on a skill %s", async (_, over) => {
    shown = skillDoc({ level: "shared", here: "applied" });
    await started(over);
    expect(offered()).toEqual([]);
  });

  it.each([
    ["locked", { locked: true }],
    ["without the permissions", { permissions: ["ui.copy"] }],
  ])("is hidden on a hook %s", async (_, over) => {
    shown = hookDoc();
    hooked = hookLook({
      state: "changed",
      distros: [{ id: "{u}", name: "Ubuntu", state: "changed", kept: true }],
    });
    await started(over);
    expect(offered()).toEqual([]);
    expect(buttons("Verify")).toHaveLength(2);
  });

  it("asks within the click itself, with nothing awaited first", async () => {
    shown = doc({ places: [outside()] });
    await started();
    act(() => {
      button("Overwrite with Tisty").click();
      expect(bridge.callForYes).toHaveBeenCalledWith("agents.keep", {
        id: "d1",
        path: "{home}/.claude/CLAUDE.md",
        keep: "tisty",
      });
    });
    await rest();
  });

  it.each([
    ["en", new Refused("locked"), "This document is locked or in the archive."],
    ["es", new Refused("locked"), es.whyLocked],
    ["es", new Refused("agents-off", "Activa Agentes primero"), "Activa Agentes primero"],
    ["en", new Error("odd"), "It could not be done, and nothing changed"],
  ])("tells a refusal in %s: %s", async (language, why, said) => {
    shown = doc({ places: [outside()] });
    refusal = why;
    await started({ language });
    await press(language === "es" ? es.agentOverwrite : "Overwrite with Tisty");
    const alerts = [...document.querySelectorAll("p[role=alert]")];
    expect(alerts.map((one) => one.textContent).join()).toContain(said);
  });
});

describe("the card as time goes by", () => {
  it("never puts a stale answer of an earlier turn over a newer one", async () => {
    const waiting: ((said: AgentDoc) => void)[] = [];
    getting = () => new Promise((done) => waiting.push(done));
    await started();
    await act(async () =>
      heard("card.changed")({ doc: "d1", locked: false, editing: false, rowsAbove: false }),
    );
    await rest();
    expect(waiting).toHaveLength(2);
    await act(async () => waiting[1](doc({ missed: ["Newer"] })));
    await rest();
    await act(async () => waiting[0](doc({ missed: ["Stale"] })));
    await rest();
    expect(fact("Not given to")).toBe("Newer");
  });

  it("tells its height once read, again when it changes, and never more than 2400", async () => {
    let free = (_: AgentDoc) => {};
    getting = () =>
      new Promise((done) => {
        free = done;
      });
    await started();
    await act(async () => resized());
    expect(sent("card.resize")).toEqual([]);
    await act(async () => free(doc()));
    await rest();
    expect(sent("card.resize")).toEqual([{ height: 121 }]);
    await act(async () => resized());
    tall = 300;
    await act(async () => resized());
    expect(sent("card.resize")).toEqual([{ height: 121 }, { height: 300 }]);
    expect(document.body.classList.contains("taller")).toBe(false);
    tall = 5000;
    await act(async () => resized());
    expect(sent("card.resize").at(-1)).toEqual({ height: 2400 });
    expect(document.body.classList.contains("taller")).toBe(true);
  });

  it("says a height of 0 for a document that carries nothing of an agent", async () => {
    shown = null;
    tall = 0;
    await started();
    expect(into.textContent).toBe("");
    expect(sent("card.resize")).toEqual([{ height: 0 }]);
  });
});

describe("Escape and closing", () => {
  const focused = () => document.activeElement?.textContent;

  it("folds the comparison and gives the focus back to its button", async () => {
    shown = doc({ places: [outside()] });
    lines = changed;
    await started();
    await press("See the file");
    await pressEscape();
    expect(document.querySelector("pre")).toBeNull();
    expect(focused()).toBe("See the file");
    await press("See the file");
    await press("Hide the file");
    expect(document.querySelector("pre")).toBeNull();
    expect(focused()).toBe("See the file");
  });

  it("folds the last thing opened first", async () => {
    shown = skillDoc({ places: [outside()] });
    lines = changed;
    await started();
    await press("See the file");
    await press("Change");
    await pressEscape();
    expect(button("Save")).toBeUndefined();
    expect(document.querySelector("pre")).not.toBeNull();
    expect(focused()).toBe("Change");
    await pressEscape();
    expect(document.querySelector("pre")).toBeNull();
    expect(focused()).toBe("See the file");
  });

  it("gives the focus back to «Change» on Cancel", async () => {
    shown = skillDoc();
    await started();
    await press("Change");
    await press("Cancel");
    expect(button("Save")).toBeUndefined();
    expect(focused()).toBe("Change");
  });

  it("folds the details of a hook's check", async () => {
    shown = hookDoc();
    await started();
    await press("Verify");
    await pressEscape();
    expect(text()).not.toContain("Registered, runs this Tisty");
    expect(focused()).toBe("Verify");
  });

  it("says a hook's latest call ran an earlier version only while the new one waits", async () => {
    const older = "ran an earlier version";
    hooked = hookLook({ state: "changed", version: "v2" });
    shown = hookDoc();
    meters.hooks = [meter({ version: "v1" })];
    await started();
    expect(text()).toContain(older);
    for (const [state, version] of [
      ["changed", "v2"],
      ["changed", null],
      ["registered", "v1"],
    ] as const) {
      hooked = hookLook({ state, version: "v2" });
      meters.hooks = [meter({ version })];
      document.body.replaceChildren();
      await started();
      expect(text()).not.toContain(older);
    }
  });

  it("folds the details of a hook's grade", async () => {
    shown = hookDoc();
    meters.hooks = [meter()];
    await started();
    await press("Details");
    expect(button("Hide details")).toBeDefined();
    await pressEscape();
    expect(focused()).toBe("Details");
  });

  it("says why there is nothing to compare, and still shows the file", async () => {
    shown = doc({ places: [outside()] });
    uncompared = new Refused("missing");
    await started();
    await press("See the file");
    expect(text()).toContain("no longer there");
    await press("The whole file");
    expect(text()).not.toContain("no longer there");
  });

  it("reads a distro again once a hook is registered there", async () => {
    hooked = hookLook({ distros: [{ id: "{u}", name: "Ubuntu", state: "waiting", kept: true }] });
    shown = hookDoc();
    await started();
    const looks = () => sent("agents.getHook").filter((one) => "distro" in one).length;
    await press(buttons("Verify")[1]);
    expect(looks()).toBe(1);
    await press(buttons("Register")[1]);
    expect(looks()).toBe(2);
  });

  it("says a file may hold a secret, and not that a permission lacks", async () => {
    shown = doc({ places: [outside()] });
    uncompared = new Refused("unfit", "Tisty does not let this plugin do that.", "secret");
    await started();
    await press("See the file");
    expect(text()).toContain("may hold a secret");
    expect(text()).not.toContain("permission");
  });

  it.each(["change", "link", null])("speaks of no secret when the cause is %s", async (cause) => {
    shown = doc({ places: [outside()] });
    uncompared = new Refused("unfit", "That does not fit here.", cause);
    await started();
    await press("See the file");
    expect(text()).not.toContain("may hold a secret");
  });

  it("forgets a failed read once another succeeds", async () => {
    shown = doc();
    getting = () => {
      throw new Refused("timeout");
    };
    await started();
    expect(text()).toContain("took too long");
    getting = null;
    const changed = bridge.hear.mock.calls.find(([one]) => one === "card.changed")?.[1];
    await act(async () => changed({ doc: "d1", locked: false, editing: false, rowsAbove: false }));
    await rest();
    expect(text()).not.toContain("took too long");
    expect(text()).toContain("Read by");
  });

  it("goes on with the box of the rows Tisty drew above, and has its own when there is none", async () => {
    await started({ rowsAbove: true });
    const box = () => document.querySelector("dl")?.classList;
    expect([box()?.contains("rounded-b-[10px]"), box()?.contains("rounded-[10px]")]).toEqual([
      true,
      false,
    ]);

    const changed = bridge.hear.mock.calls.find(([one]) => one === "card.changed")?.[1];
    await act(async () => changed({ doc: "d1", locked: false, editing: false, rowsAbove: false }));
    await rest();
    expect(box()?.contains("rounded-[10px]")).toBe(true);
  });

  it("says its height again after each change of the document", async () => {
    await started();
    const before = sent("card.resize").length;
    const changed = bridge.hear.mock.calls.find(([one]) => one === "card.changed")?.[1];
    await act(async () => changed({ doc: "d1", locked: false, editing: false, rowsAbove: false }));
    await rest();
    expect(sent("card.resize")).toHaveLength(before + 1);
    expect(sent("card.resize").at(-1)).toEqual({ height: 121 });
  });
});

describe("the entry a hook came from", () => {
  const from = (state: HookLook["originals"][number]["state"]) => {
    shown = hookDoc();
    const path = "{home}/.claude/settings.json";
    hooked = hookLook({ state: "registered", originals: [{ agent: "claude-code", path, state }] });
  };
  const entry = (what: string) => ({
    method: "agents.setHookEntry",
    args: { id: "d1", agent: "claude-code", path: "{home}/.claude/settings.json", do: what },
  });

  it.each([
    ["offer", "Take out Claude Code's entry", "take"],
    ["taken", "Put it back", "return"],
    ["left-out", "Yes, put it back", "return"],
    ["left-out", "No, leave it without this script", "forget"],
  ] as const)("in «%s» offers «%s»", async (state, label, what) => {
    from(state);
    await started();
    await press(label);
    expect(asked).toEqual([entry(what)]);
  });

  it("shows it is out after the yes, though Tisty was busy when it was read again", async () => {
    from("offer");
    await started();
    from("taken");
    const reads = bridge.call.getMockImplementation() as (...one: unknown[]) => Promise<unknown>;
    const { Refused } = await import("../src/bridge");
    let left = 6;
    bridge.call.mockImplementation((...one: unknown[]) => {
      if (left === 0) return reads(...one);
      left -= 1;
      return Promise.reject(new Refused("busy"));
    });
    await press("Take out Claude Code's entry");
    await rest(1_000);

    expect(left).toBe(0);
    expect(button("Put it back")).toBeDefined();
    expect(document.querySelector("[role=alert]")).toBeNull();
  });

  it("is only told when Tisty leaves it alone, or on a locked hook", async () => {
    const offered = () =>
      [...document.querySelectorAll("button")].some((one) =>
        /entry|put it back|leave it without/i.test(one.textContent ?? ""),
      );
    from("speaks");
    await started();
    expect(offered()).toBe(false);
    document.body.replaceChildren();
    from("offer");
    await started({ locked: true });
    expect(text()).toContain("Claude Code still has this script in ~/.claude/settings.json");
    expect(text()).toContain("so it runs twice");
    expect(offered()).toBe(false);
  });
});

describe("trying a hook once", () => {
  const TRIED = {
    code: 2,
    error: { text: "no rm", cut: false },
    timedOut: false,
    tookMs: 41,
    needs: null,
  };

  it("runs it from its details and tells how it ended", async () => {
    shown = hookDoc();
    ended = TRIED;
    await started();
    expect(button("Try it once")).toBeUndefined();
    await press("Verify");
    await press("Try it once");
    expect(asked).toEqual([{ method: "agents.runHook", args: { id: "d1" } }]);
    expect(text()).toContain("It ended with 2: it stops the call · 41 ms");
    expect(text()).toContain("no rm");
  });

  it("shows no room for an error the script did not write", async () => {
    shown = hookDoc();
    ended = { ...TRIED, error: { text: "", cut: false } };
    await started();
    await press("Verify");
    await press("Try it once");
    expect(document.querySelector("dd [role=status]")).not.toBeNull();
    expect(document.querySelector("dd [role=status] pre")).toBeNull();
  });

  it.each([
    [true, "no rm"],
    [true, ""],
    [false, "no rm"],
  ])("says there is more than it shows only when it was cut (%s, «%s»)", async (cut, said) => {
    shown = hookDoc();
    ended = { ...TRIED, error: { text: said, cut } };
    await started();
    await press("Verify");
    await press("Try it once");
    expect(text().includes("It wrote more than is shown here.")).toBe(cut);
  });

  it("tells nothing of a try the person declined", async () => {
    shown = hookDoc();
    answer = "declined";
    ended = { ...TRIED, code: null, tookMs: null, error: null };
    await started();
    await press("Verify");
    await press("Try it once");
    expect(document.querySelector("dd [role=status]")).toBeNull();
  });

  it("runs in the distro its details are of", async () => {
    shown = hookDoc();
    hooked = hookLook({ distros: [{ id: "{u}", name: "Ubuntu", state: "waiting", kept: true }] });
    ended = { ...TRIED, code: null, needs: "py" };
    await started();
    await press(buttons("Verify")[1]);
    await press("Try it once");
    expect(asked).toEqual([{ method: "agents.runHook", args: { id: "d1", distro: "{u}" } }]);
    expect(text()).toContain("Nothing in Ubuntu runs a .py script");
  });

  it("is not offered when nothing here runs it", async () => {
    shown = hookDoc();
    hooked = hookLook({ needs: "py" });
    await started();
    await press("Verify");
    expect(button("Try it once")).toBeUndefined();
  });
});

describe("the menu of a skill's folder", () => {
  const more = () =>
    [...document.querySelectorAll<HTMLButtonElement>("button")].filter(
      (one) => one.getAttribute("aria-label") === "More for this copy",
    );

  it("asks Tisty to open it under the button of its folder", async () => {
    shown = skillDoc();
    await started();
    const second = more()[1];
    second.getBoundingClientRect = () => ({ left: 300, bottom: 80 }) as DOMRect;
    await act(async () => second.click());
    expect(sent("card.openMenu")).toEqual([
      { kind: "agent-place", path: shown?.places[1].path, x: 300, y: 84 },
    ]);
  });

  it("is not there with the folder off or a place not allowed", async () => {
    shown = skillDoc();
    await started();
    expect(more()).toHaveLength(2);
    document.body.replaceChildren();
    shown = skillDoc({ folderOff: true });
    await started();
    expect(more()).toEqual([]);
    document.body.replaceChildren();
    shown = skillDoc({ places: [place({ state: { kind: "no-consent" } })] });
    await started();
    expect(more()).toEqual([]);
  });
});
