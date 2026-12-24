import type {
  AgentDoc,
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
import type { AgentHook } from "../src/rows";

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
  id: "d1",
  name: "guard",
  event: "before-tool",
  tools: "shell",
  timeoutSeconds: 10,
  agents: ["claude-code", "codex"],
  script: "exit 0",
  state: "waiting",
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
  doc: "d1",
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
