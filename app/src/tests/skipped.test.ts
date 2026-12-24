import { beforeEach, describe, expect, it } from "vitest";
import { hushedHere, printed } from "../agentsAmiss";
import { attention, type Checked, firstSteps, type Item, type Known } from "../attention";
import type { About, Carrying, Settings } from "../core";
import { adopt } from "../locales";
import {
  forgetMended,
  type Looked,
  parted,
  partedSteps,
  recover,
  recoverStep,
  skip,
  skippedHere,
  skipSteps,
} from "../skipped";
import { lostOne, skillsFor } from "./knownFor";

const NOW = new Date(2026, 10, 21, 10, 0, 0);
const DAY = 86_400_000;
const daysAgo = (days: number) => new Date(NOW.getTime() - days * DAY).toISOString();
const later = (ms: number) => new Date(NOW.getTime() + ms);

const carrying = (over: Partial<Carrying> = {}): Carrying => ({
  asked: true,
  greets: false,
  meetsPlugins: false,
  open: 3,
  archived: 1,
  lists: 1,
  attachments: 0,
  weight: 1_000,
  carries: 8_000_000_000,
  mode: "alone",
  cloudOffered: true,
  clouds: [],
  freesSpace: false,
  backedUpAt: daysAgo(2),
  ...over,
});

const build = (phrase: "ok" | "loose" | "none" = "ok", door: string | null = null): About => ({
  version: "1.49.0",
  sandbox: null,
  repository: "",
  license: "AGPL-3.0-only",
  store: "",
  candidates: false,
  candidatesApply: true,
  autoUpdates: false,
  autoUpdatesApply: true,
  keptByTheStore: false,
  standing: { phrase, door, looked: daysAgo(0) },
});

const kept: Settings = {
  quiet: [],
  holds: "everywhere",
  shares: true,
  onlySharedAbove: 0,
  historyDays: 90,
};

const known = (over: Partial<Known> = {}): Known => ({
  state: carrying(),
  foot: null,
  build: build(),
  kept,
  keys: "Ctrl+Alt+T",
  alias: "Mario",
  ready: null,
  checked: null,
  wired: null,
  ...over,
});

const mini = { id: "mac-1", name: "Mac mini", signs: "aa" };
const checked = (prints: string[], over: Partial<Checked> = {}): Checked => ({
  many: prints.length,
  prints,
  at: daysAgo(0),
  waiting: [],
  ...over,
});
const skills = (version = "1.50.0", standing: "write" | "current" = "write") =>
  skillsFor({
    version,
    on: true,
    landing: [{ assistant: "claude", at: "/a/SKILL.md", standing, readers: ["claude"] }],
  });
const agents = (over: Partial<Known>) => known({ build: build("ok", "espino 3"), ...over });
const old = (days = 47) => known({ state: carrying({ backedUpAt: daysAgo(days) }) });
const synced = carrying({ mode: "folder", chosen: "C:/OneDrive/Tisty", heard: daysAgo(5) });
const update = (version: string) =>
  known({ ready: { version, route: "store", installs: false, coming: "queued" } });

const only = (from: Known): Item => {
  const items = attention(from, NOW) ?? [];
  expect(items).toHaveLength(1);
  return items[0];
};

const left = (from: Known, now = NOW) =>
  parted(attention(from, NOW), skippedHere.current(), now).items?.map((one) => one.key);

const mend = (over: Partial<Looked> = {}) =>
  forgetMended({ phrase: "ok", checked: null, machines: null, skills: null, ...over });

beforeEach(() => {
  adopt("es");
  hushedHere.put({ said: [] });
  skippedHere.put({});
});

describe("how each notice can be put away", () => {
  it.each([
    ["backup", old(), ["month", "never"]],
    ["phrase", known({ build: build("loose") }), ["month"]],
    ["quiet sync", known({ state: synced, foot: { kind: "ok" } }), ["week"]],
    ["sync lost", known({ state: synced, foot: { kind: "lost" } }), undefined],
    ["sync paused", known({ state: synced, foot: { kind: "paused" } }), undefined],
    ["sync look", known({ state: synced, foot: { kind: "look", putOff: false } }), undefined],
    ["update", update("1.50.0"), ["version"]],
    ["update unnamed by the Store", update(""), ["month"]],
    ["waiting machine", known({ machines: [mini] }), ["machine"]],
    ["health", known({ checked: checked(["rebuild"]) }), ["skip"]],
    ["keys", known({ keys: null }), ["never"]],
    ["agents lost", agents({ wired: [lostOne("Cursor")] }), ["skip"]],
    ["agents skills", agents({ skills: skills() }), ["skip"]],
  ])("%s", (_, from, exits) => {
    expect(only(from).exits).toEqual(exits);
  });

  it("never puts away what has no way out, whatever was kept", () => {
    skippedHere.put({ sync: { said: [], always: true } });
    expect(left(known({ state: synced, foot: { kind: "lost" } }))).toEqual(["sync"]);
  });
});

describe("a skipped notice", () => {
  it.each([
    ["quiet sync", known({ state: synced, foot: { kind: "ok" } }), "week", 7],
    ["phrase", known({ build: build("loose") }), "month", 30],
    ["backup", old(), "month", 30],
    ["unnamed update", update(""), "month", 30],
  ] as const)("comes back when the term of %s is over", (_, from, how, days) => {
    const item = only(from);
    skip(item, how, NOW.getTime());
    expect(left(from, later(days * DAY - 1))).toEqual([]);
    expect(left(from, later(days * DAY))).toEqual([item.key]);
  });

  it.each([
    ["another version", update("1.50.0"), update("1.51.0")],
    ["a named version after an unnamed one", update(""), update("1.51.0")],
    [
      "another key of the machine",
      known({ machines: [mini] }),
      known({ machines: [{ ...mini, signs: "bb" }] }),
    ],
    ["a new backup date", old(47), old(46)],
    [
      "a new finding",
      known({ checked: checked(["rebuild"]) }),
      known({ checked: checked(["rebuild", "missing|1"]) }),
    ],
    ["a new skills version", agents({ skills: skills() }), agents({ skills: skills("1.51.0") })],
    [
      "another broken agent",
      agents({ wired: [lostOne("Cursor")] }),
      agents({ wired: [lostOne("Cursor"), lostOne("Codex")] }),
    ],
  ])("comes back for %s", (_, was, now) => {
    const item = only(was);
    skip(item, item.exits?.[0] ?? "skip", NOW.getTime());
    expect(left(was)).toEqual([]);
    expect(left(now)).toEqual([item.key]);
  });

  it.each([
    [
      "findings",
      known({ checked: checked(["rebuild", "missing|1"]) }),
      known({ checked: checked(["missing|1"]) }),
    ],
    [
      "agents",
      agents({ wired: [lostOne("Cursor"), lostOne("Codex")] }),
      agents({ wired: [lostOne("Codex")] }),
    ],
  ])("stays away when fewer %s are left than were skipped", (_, was, now) => {
    skip(only(was), "skip");
    expect(left(now)).toEqual([]);
  });

  it("stays away for good once told never, a new backup included", () => {
    skip(only(old(47)), "never", NOW.getTime());
    expect(left(old(31), later(400 * DAY))).toEqual([]);
  });

  it("is listed apart, and returns on being asked back", () => {
    const item = only(old());
    skip(item, "month", NOW.getTime());
    const apart = () => parted(attention(old(), NOW), skippedHere.current(), NOW).skipped;
    expect(apart().map((one) => one.key)).toEqual(["backup"]);
    recover(item);
    expect(apart()).toEqual([]);
    expect(left(old())).toEqual(["backup"]);
  });

  it("shares what was put off of lost agents with the sidebar, both ways", () => {
    const cursor = lostOne("Cursor");
    const from = agents({ wired: [cursor] });
    const item = only(from);
    hushedHere.put({ said: ["elsewhere|zed|/x"] });
    skip(item, "skip");
    expect(hushedHere.current().said).toEqual(["elsewhere|zed|/x", printed(cursor, "lost")]);
    expect(skippedHere.current()).toEqual({});
    expect(left(from)).toEqual([]);
    recover(item);
    expect(hushedHere.current().said).toEqual(["elsewhere|zed|/x"]);
    hushedHere.put({ said: [printed(cursor, "lost")] });
    expect(left(from)).toEqual([]);
  });

  it("is read back from what was kept, dropping what is not a skip", () => {
    const stop = skippedHere.subscribe(() => {});
    localStorage.setItem(
      "tisty.notices.skipped",
      JSON.stringify({ a: { said: ["x", 1], until: "no", always: 1 }, b: null, c: "no" }),
    );
    window.dispatchEvent(new StorageEvent("storage", { key: "tisty.notices.skipped" }));
    expect(skippedHere.current()).toEqual({ a: { said: ["x"] } });
    stop();
  });
});

describe("what was mended", () => {
  it.each(["ok", "elsewhere", "none"])("forgets a skipped phrase once it reads %s", (phrase) => {
    const from = known({ build: build("loose") });
    skip(only(from), "month", NOW.getTime());
    mend({ phrase: "loose" });
    mend({ phrase: undefined });
    expect(left(from)).toEqual([]);
    mend({ phrase });
    expect(left(from)).toEqual(["phrase"]);
  });

  it("says a computer again once it was confirmed and waits with the same key", () => {
    const from = known({ machines: [mini] });
    skip(only(from), "machine", NOW.getTime());
    mend({ machines: [mini] });
    expect(left(from)).toEqual([]);
    mend({ machines: [] });
    expect(left(from)).toEqual(["machine-mac-1"]);
  });

  it("says the skills again once they were up to date and fell behind the same way", () => {
    const from = agents({ skills: skills() });
    skip(only(from), "skip");
    mend({ skills: skills() });
    expect(left(from)).toEqual([]);
    mend({ skills: skills("1.50.0", "current") });
    expect(left(from)).toEqual(["agents-skills"]);
  });

  it("forgets nothing of computers or skills that were not read", () => {
    skip(only(known({ machines: [mini] })), "machine", NOW.getTime());
    skip(only(agents({ skills: skills() })), "skip");
    mend({ machines: null, skills: null });
    expect(Object.keys(skippedHere.current())).toEqual(["machine-mac-1", "agents-skills"]);
  });

  it("says a finding again once it was mended and broke the same way", () => {
    const from = known({ checked: checked(["rebuild"]) });
    skip(only(from), "skip");
    mend({ checked: checked([]) });
    expect(left(from)).toEqual(["health"]);
  });

  it("narrows what was skipped to what is still broken", () => {
    const both = known({ checked: checked(["rebuild", "missing|1"]) });
    skip(only(both), "skip");
    mend({ checked: checked(["missing|1"]) });
    expect(skippedHere.current().health?.said).toEqual(["missing|1"]);
    expect(left(both)).toEqual(["health"]);
  });

  it("takes nothing as mended from a check that could not run whole, or from none", () => {
    skip(only(known({ checked: checked(["rebuild"]) })), "skip");
    mend({ checked: checked([], { missed: "x" }) });
    mend({ checked: null });
    expect(skippedHere.current().health?.said).toEqual(["rebuild"]);
  });
});

describe("the first steps put away", () => {
  const fresh = () =>
    firstSteps(
      known({
        state: carrying({ asked: false, backedUpAt: undefined }),
        build: build("none"),
        alias: null,
      }),
    ) ?? [];
  const shown = (steps = fresh()) => partedSteps(steps, skippedHere.current());

  it("go one by one and come back one by one", () => {
    const [sync] = fresh();
    skipSteps([sync]);
    expect(shown().steps?.map((one) => one.key)).toEqual(["phrase", "backup", "alias", "agent"]);
    expect(shown().skippedSteps.map((one) => one.key)).toEqual(["sync"]);
    recoverStep(sync);
    expect(shown().skippedSteps).toEqual([]);
  });

  it("go all at once, leaving what is already done", () => {
    const steps = fresh().map((one) => ({ ...one, done: one.key === "sync" }));
    skipSteps(steps);
    expect(shown(steps).steps?.map((one) => one.key)).toEqual(["sync"]);
    expect(shown(steps).skippedSteps).toHaveLength(4);
  });

  it("stop counting as skipped once done", () => {
    skipSteps(fresh());
    const steps = fresh().map((one) => ({ ...one, done: true }));
    expect(shown(steps).skippedSteps).toEqual([]);
    expect(shown(steps).steps).toHaveLength(5);
  });

  it("do not take the backup notice with the backup step", () => {
    skipSteps(fresh().filter((one) => one.key === "backup"));
    expect(left(old())).toEqual(["backup"]);
  });
});
