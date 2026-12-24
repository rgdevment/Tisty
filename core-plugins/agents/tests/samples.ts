import assert from "node:assert/strict";
import type {
  AgentDoc,
  AgentLine,
  AgentRow,
  DocCard,
  FolderCard,
  HookLook,
  Look,
  HookMeter as Meter,
  AgentPlace as Place,
  SkillMeter,
  TistyMethods,
} from "tisty-api";
import type { AgentHook } from "../src/core/tree.ts";

/** The document the simulated Tisty opens a card on. */
export const DOC = "2026-01-01-card.md";

type Checked = TistyMethods["agents.check"]["value"];

export const look = (over: Partial<Look> = {}): Look =>
  ({
    theme: { ink: "#111" },
    hues: {},
    urgent: "#c00",
    lift: "none",
    dark: false,
    language: "en",
    ...over,
  }) as Look;

export const place = (over: Partial<Place> = {}): Place => ({
  agent: "claude",
  name: "Claude Code",
  path: "{home}/.claude/CLAUDE.md",
  state: { kind: "synced" },
  shared: 1,
  changedAt: null,
  bytes: 1500,
  copies: [],
  heldBy: [],
  clash: false,
  theirs: null,
  readers: ["Claude Code"],
  folder: "",
  ...over,
});

export const doc = (over: Partial<AgentDoc> = {}): AgentDoc => ({
  kind: "rule",
  level: "global",
  levelName: null,
  name: "style.md",
  label: "Style",
  code: false,
  folderOff: false,
  called: { title: "Style", of: { kind: "mine" } },
  rivals: [],
  here: "away",
  print: "p1",
  places: [place()],
  proposal: null,
  own: { about: null, fields: [], raw: null },
  missed: [],
  unasked: [],
  absent: [],
  copyTo: [],
  clipboard: false,
  agreeing: null,
  wrote: null,
  ...over,
});

export const skillMeter = (over: Partial<SkillMeter> = {}): SkillMeter => ({
  name: "tidy",
  uses: 3,
  byAgent: 2,
  byPerson: 1,
  lastAt: "2026-06-09T10:00:00Z",
  usedDays: 2,
  unseenIn: [],
  alwaysTokens: 120,
  onUseTokens: 900,
  ...over,
});

export const hookLook = (over: Partial<HookLook> = {}): HookLook => ({
  id: DOC,
  name: "guard",
  event: "before-tool",
  tools: "shell",
  timeoutSeconds: 10,
  agents: ["claude-code", "codex"],
  script: "exit 0",
  state: "waiting",
  doorOpen: true,
  kept: true,
  version: "v2",
  needs: null,
  came: null,
  places: [
    {
      agent: "claude-code",
      name: "Claude Code",
      path: "{home}/.claude/settings.json",
      state: "there",
      wouldOverride: null,
      sought: null,
      trustedByHand: false,
    },
  ],
  distros: [],
  originals: [],
  ...over,
});

export const meter = (over: Partial<Meter> = {}): Meter => ({
  name: "guard",
  doc: DOC,
  calls: 40,
  timed: 40,
  typicalMs: 200,
  slowMs: 900,
  slowShare: 0.1,
  timeoutSeconds: 10,
  unchecked: 0,
  counts: {
    timedOut: 0,
    cutByAgent: 0,
    failed: 0,
    changed: 0,
    noInterpreter: 0,
    notStarted: 0,
    unregistered: 0,
    distroUnread: 0,
    notAllowed: 0,
    turnedOff: 0,
    published: 0,
  },
  ran: 40,
  totalMs: 8000,
  acted: 2,
  firstAt: "2026-06-01T10:00:00Z",
  days: [],
  slowest: [],
  tools: [],
  toolsRest: null,
  seats: [],
  versions: [],
  version: null,
  lastAt: "2026-06-09T10:00:00Z",
  warning: null,
  score: {
    grade: 4,
    wait: null,
    before: null,
    cap: null,
    sinceAt: null,
    parts: [{ kind: "reliable", grade: 4, why: "all", advice: null }],
    signals: [],
    versions: [],
  },
  ...over,
});

export const state = (over: Partial<Checked> = {}): Checked => ({
  folder: "root",
  home: null,
  held: 0,
  consented: true,
  allOn: true,
  doorOpen: true,
  agents: [],
  ...over,
});

export const row = (id: string, over: Partial<AgentRow> = {}): AgentRow => ({
  id,
  everyone: true,
  kind: "rule",
  level: "global",
  name: `${id}.md`,
  label: id,
  skill: null,
  ...over,
});

export const hook = (id: string, over: Partial<AgentHook> = {}): AgentHook => ({
  kind: "tisty",
  id,
  name: id,
  event: "stop",
  tools: "any",
  timeoutSeconds: 10,
  agents: ["claude-code"],
  state: "registered",
  everyone: true,
  ...over,
});

export const folder = (id: string, parent: string | null, name = id): FolderCard =>
  ({ id, parent, name, color: null, icon: null }) as FolderCard;

export const docCard = (id: string, inside: string, over: Partial<DocCard> = {}): DocCard =>
  ({ id, folder: inside, archived: false, pageOf: null, ...over }) as DocCard;

export const skillDoc = (over: Partial<AgentDoc> = {}) =>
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

export const skillBody = (name = "tidy", about = "Tidies up", many = 3) =>
  `---\nagent: global/skill/tidy/SKILL.md\n---\n---\nname: ${name}\ndescription: ${about}\n---\n${"a line\n".repeat(many)}`;

export const hookDoc = (over: Partial<AgentDoc> = {}) =>
  doc({ kind: "hook", name: "guard", here: "hook-waiting", places: [], ...over });

export const outside = (over: Partial<Place> = {}) =>
  place({ state: { kind: "outside", mine: true, gone: false }, ...over });

export const changed: readonly AgentLine[] = [
  { side: "same", text: "one" },
  { side: "tisty", text: "two" },
  { side: "file", text: "three" },
];

const pruned = (actual: unknown, expected: unknown): unknown => {
  if (Array.isArray(expected) && Array.isArray(actual) && actual.length === expected.length)
    return actual.map((one, at) => pruned(one, expected[at]));
  if (!expected || !actual || typeof expected !== "object" || Array.isArray(expected))
    return actual;
  const held = actual as Readonly<Record<string, unknown>>;
  return Object.fromEntries(
    Object.entries(expected).map(([key, value]) => [key, pruned(held[key], value)]),
  );
};

/** Objects may say more than is expected of them; lists may not. */
export const like = (actual: unknown, expected: unknown) =>
  assert.deepStrictEqual(pruned(actual, expected), expected);

const DAY_MS = 86_400_000;
export const daysAgo = (days: number) => new Date(Date.now() - days * DAY_MS);
export const dayKey = (at: Date) =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

const FIGURES = { typicalMs: 200, slowMs: 2000, slowShare: 0.6 };
const tallied = (calls: number, over: { ran?: number; unchecked?: number } = {}) => ({
  calls,
  ran: calls,
  timeoutSeconds: 3,
  acted: 0,
  timed: calls,
  unchecked: 0,
  ...FIGURES,
  ...over,
});

/** A hook that has been measured in every way there is. */
export const fullMeter = (over: Partial<Meter> = {}): Meter => {
  const base = meter();
  assert.ok(base.score);
  return meter({
    unchecked: 3,
    counts: { ...base.counts, timedOut: 2, failed: 1 },
    ran: 328,
    totalMs: 3_725_000,
    acted: 2,
    days: [3, 2, 1].map((back) => ({
      day: dayKey(daysAgo(back)),
      calls: back,
      acted: back === 1 ? 1 : 0,
      unchecked: back === 2 ? 1 : 0,
    })),
    slowest: [{ at: "2026-06-08T10:00:00Z", tookMs: 12_000, acted: true, tool: null }],
    tools: [{ name: "Bash", totalMs: 65_000, ...tallied(200), acted: 20 }],
    toolsRest: { tools: 3, calls: 40, totalMs: 9_000 },
    seats: [
      { name: null, ...tallied(300) },
      { name: "Ubuntu", ...tallied(40) },
    ],
    versions: [
      { name: "v2", ...tallied(140) },
      { name: "v1", ...tallied(200) },
    ],
    version: "v2",
    warning: { slow: true, unchecked: 3, most: "timed-out", lastAt: null },
    score: {
      ...base.score,
      grade: 2,
      before: 4,
      sinceAt: daysAgo(1).toISOString(),
      parts: [
        { kind: "reliable", grade: 2, why: "some", advice: "verify", count: 3, of: 340 },
        { kind: "fits", grade: null, why: "narrow", advice: "narrow", name: "any", to: "shell" },
      ],
      signals: [
        { kind: "network", level: "medium" },
        { kind: "secret", level: "high" },
      ],
      versions: [
        { version: "v2", grade: 2 },
        { version: "v1", grade: null },
      ],
    },
    ...over,
  });
};
